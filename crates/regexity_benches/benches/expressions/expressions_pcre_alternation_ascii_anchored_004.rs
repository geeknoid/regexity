//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_anchored_004";
regexity::regex!(Native0, "^application/(xml|javascript)$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^application/(xml|javascript)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^:(under|over)$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^:(under|over)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^example\\.codecity\\.(academy|games)$",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^example\\.codecity\\.(academy|games)$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\Ain:(created|mine)\\z", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\Ain:(created|mine)\\z", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^:(count|value)$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^:(count|value)$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\Ain:(watching|tracking)\\z", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\Ain:(watching|tracking)\\z", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^text/(xml|javascript)$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^text/(xml|javascript)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^\\* (BYE|BAD) ", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^\\* (BYE|BAD) ", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^db_(table|sequence)_", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^db_(table|sequence)_", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^multipart\\/(related|relative|mixed)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^multipart\\/(related|relative|mixed)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^:(raw|content|text)$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^:(raw|content|text)$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^widgetEventsget(Action|Name|Category)secondaryDimension",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^widgetEventsget(Action|Name|Category)secondaryDimension",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^multipart\\/(related|relative|mixed|alternative)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^multipart\\/(related|relative|mixed|alternative)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^/(LICENSE\\.txt|composer\\.lock|composer\\.json|\\.htaccess)$",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^/(LICENSE\\.txt|composer\\.lock|composer\\.json|\\.htaccess)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^:(handle|header|uniqueid|seconds)$",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^:(handle|header|uniqueid|seconds)$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^:(is|contains|matches|regex)$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^:(is|contains|matches|regex)$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^\\* (LIST|LSUB|STATUS|MYRIGHTS) ",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^\\* (LIST|LSUB|STATUS|MYRIGHTS) ", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^tests/(unit|integration|migration|devops)/",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^tests/(unit|integration|migration|devops)/",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^rcube_(cache|db|session|spellchecker)_",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^rcube_(cache|db|session|spellchecker)_",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^:(localpart|domain|all|user|detail)$",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^:(localpart|domain|all|user|detail)$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^:(mime|anychild|type|subtype|contenttype|param)$",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^:(mime|anychild|type|subtype|contenttype|param)$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^/(\\.git|cache|bin|logs|backup|webserver-configs|tests)/",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^/(\\.git|cache|bin|logs|backup|webserver-configs|tests)/",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^border-(normal|rounded|double|tall|wide|tall-medium|wide-medium|tall-large|wide-large)$",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^border-(normal|rounded|double|tall|wide|tall-medium|wide-medium|tall-large|wide-large)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^image/(png|jpg|jpeg|gif|bmp|tif|tiff|webp|avif)$",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^image/(png|jpg|jpeg|gif|bmp|tif|tiff|webp|avif)$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^http://((?:www|nice|libopenraw|liboil|telepathy|xorg)\\.)?freedesktop\\.org/(?:wiki/)?",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^http://((?:www|nice|libopenraw|liboil|telepathy|xorg)\\.)?freedesktop\\.org/(?:wiki/)?",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^Possibly(False|Null)?", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^Possibly(False|Null)?", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^https?://(sourceforge|sf)\\.", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^https?://(sourceforge|sf)\\.", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^https?://(?:www\\.)?(?:youtube\\.com/watch|youtu\\.be/)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^https?://(?:www\\.)?(?:youtube\\.com/watch|youtu\\.be/)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^https?://(?:clips\\.twitch\\.tv/embed\\?clip=|www\\.twitch\\.tv/[a-zA-Z0-9_]+/clip/|clips\\.twitch\\.tv/)([a-zA-Z0-9_\\-]+)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^https?://(?:clips\\.twitch\\.tv/embed\\?clip=|www\\.twitch\\.tv/[a-zA-Z0-9_]+/clip/|clips\\.twitch\\.tv/)([a-zA-Z0-9_\\-]+)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^data:image\\/(?:png|jpe?g|gif|webp);base64,[a-z0-9+\\/=]+$",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^data:image\\/(?:png|jpe?g|gif|webp);base64,[a-z0-9+\\/=]+$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\AMicrosoft\\.(?:OneDrive|WSL)\\z",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\AMicrosoft\\.(?:OneDrive|WSL)\\z", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\Ahttps://rubygems\\.org/(?:downloads|gems)/",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\Ahttps://rubygems\\.org/(?:downloads|gems)/",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12377usize,
        id: "2a3209e73f1454bf",
        pattern: "^application/(xml|javascript)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/sinatra/sinatra/blob/cb22afd7902b566b6eaba6c4ea89739494a65d12/lib/sinatra/base.rb",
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
        index: 10540usize,
        id: "3147895de1cfabe6",
        pattern: "^:(under|over)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve_script.php",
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
        index: 12499usize,
        id: "7078b12a663c829f",
        pattern: "^example\\.codecity\\.(academy|games)$",
        engine: "NGINX PCRE",
        url: "https://github.com/google/CodeCity/blob/fa1bd2734b806559ffaf86ed765a7446bfccec3a/etc/cc-subdomain.conf",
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
        index: 7251usize,
        id: "7e97a5a68b22dfbd",
        pattern: "\\Ain:(created|mine)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 10534usize,
        id: "8d97c552a7b9be36",
        pattern: "^:(count|value)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve_script.php",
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
        index: 7253usize,
        id: "adccd3712d7fc274",
        pattern: "\\Ain:(watching|tracking)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 12875usize,
        id: "c9fa3d6ed55f7bc8",
        pattern: "^text/(xml|javascript)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/sinatra/sinatra/blob/cb22afd7902b566b6eaba6c4ea89739494a65d12/lib/sinatra/base.rb",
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
        index: 11742usize,
        id: "0cf2c0475375095f",
        pattern: "^\\* (BYE|BAD) ",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 12462usize,
        id: "aed03d57d8e277d1",
        pattern: "^db_(table|sequence)_",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_install.php",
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
        index: 12723usize,
        id: "2a22d0d4d25e2717",
        pattern: "^multipart\\/(related|relative|mixed)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_message.php",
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
        index: 10539usize,
        id: "d62c63afe0fb2204",
        pattern: "^:(raw|content|text)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve_script.php",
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
        index: 12948usize,
        id: "15709fc1af522f30",
        pattern: "^widgetEventsget(Action|Name|Category)secondaryDimension",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/ScheduledReports/WidgetReportMapper.php",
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
        index: 12724usize,
        id: "96a66d8b255cc5d6",
        pattern: "^multipart\\/(related|relative|mixed|alternative)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_message.php",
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
        index: 10424usize,
        id: "741639f81ae7e59b",
        pattern: "^/(LICENSE\\.txt|composer\\.lock|composer\\.json|\\.htaccess)$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/router.php",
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
        index: 10535usize,
        id: "8cd9566a2868912c",
        pattern: "^:(handle|header|uniqueid|seconds)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve_script.php",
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
        index: 10536usize,
        id: "f4a6a1de15b82dbf",
        pattern: "^:(is|contains|matches|regex)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve_script.php",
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
        index: 11743usize,
        id: "1ba73833f3179641",
        pattern: "^\\* (LIST|LSUB|STATUS|MYRIGHTS) ",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 12872usize,
        id: "6ce1993c4df42c92",
        pattern: "^tests/(unit|integration|migration|devops)/",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/Danger/Rules/MissingPackageAttributeInTests.php",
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
        index: 12815usize,
        id: "d159a620ade96494",
        pattern: "^rcube_(cache|db|session|spellchecker)_",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/bootstrap.php",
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
        index: 10537usize,
        id: "b553ff6191ae217f",
        pattern: "^:(localpart|domain|all|user|detail)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve_script.php",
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
        index: 10538usize,
        id: "f75a8dee4dea5744",
        pattern: "^:(mime|anychild|type|subtype|contenttype|param)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve_script.php",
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
        index: 10432usize,
        id: "8f53b845a565f046",
        pattern: "^/(\\.git|cache|bin|logs|backup|webserver-configs|tests)/",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/router.php",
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
        index: 12403usize,
        id: "0d8107ac434c62b4",
        pattern: "^border-(normal|rounded|double|tall|wide|tall-medium|wide-medium|tall-large|wide-large)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Tui/Style/TailwindStylesheet.php",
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
        index: 12673usize,
        id: "315e3d21eaf43747",
        pattern: "^image/(png|jpg|jpeg|gif|bmp|tif|tiff|webp|avif)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/image_onebox.rb",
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
        index: 12573usize,
        id: "32ce70e905e8f50c",
        pattern: "^http://((?:www|nice|libopenraw|liboil|telepathy|xorg)\\.)?freedesktop\\.org/(?:wiki/)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/homepage_helper.rb",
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
        index: 10828usize,
        id: "9a23e59b3117519e",
        pattern: "^Possibly(False|Null)?",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Config.php",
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
        index: 12637usize,
        id: "33889a0d1de0cb27",
        pattern: "^https?://(sourceforge|sf)\\.",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12634usize,
        id: "0aa18bb8cbd6c727",
        pattern: "^https?://(?:www\\.)?(?:youtube\\.com/watch|youtu\\.be/)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/theme.php",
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
        index: 12633usize,
        id: "64be706d11a42c67",
        pattern: "^https?://(?:clips\\.twitch\\.tv/embed\\?clip=|www\\.twitch\\.tv/[a-zA-Z0-9_]+/clip/|clips\\.twitch\\.tv/)([a-zA-Z0-9_\\-]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/twitch_clips_onebox.rb",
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
        index: 12459usize,
        id: "0c38ecdaf0fc28a1",
        pattern: "^data:image\\/(?:png|jpe?g|gif|webp);base64,[a-z0-9+\\/=]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Content/Media/File/SvgContentValidator.php",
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
        index: 7084usize,
        id: "859c01f3bf941d0c",
        pattern: "\\AMicrosoft\\.(?:OneDrive|WSL)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/extensions/winget.rb",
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
        index: 7237usize,
        id: "24f3eee4fcc79a46",
        pattern: "\\Ahttps://rubygems\\.org/(?:downloads|gems)/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
    fn setup_native_2a3209e73f1454bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A3209E73F1454BF,
        GROUP_NAME,
        "count_pcre_application_xml_javascript_2a3209e73f1454bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a3209e73f1454bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a3209e73f1454bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a3209e73f1454bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a3209e73f1454bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a3209e73f1454bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a3209e73f1454bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a3209e73f1454bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a3209e73f1454bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a3209e73f1454bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a3209e73f1454bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a3209e73f1454bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a3209e73f1454bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a3209e73f1454bf)]
    fn native_2a3209e73f1454bf(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a3209e73f1454bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a3209e73f1454bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A3209E73F1454BF,
        GROUP_NAME,
        "count_rust_application_xml_javascript_2a3209e73f1454bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a3209e73f1454bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a3209e73f1454bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a3209e73f1454bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a3209e73f1454bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a3209e73f1454bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a3209e73f1454bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a3209e73f1454bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a3209e73f1454bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a3209e73f1454bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a3209e73f1454bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a3209e73f1454bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a3209e73f1454bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a3209e73f1454bf)]
    fn rust_2a3209e73f1454bf(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a3209e73f1454bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a3209e73f1454bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A3209E73F1454BF,
        GROUP_NAME,
        "count_rust_application_xml_javascript_2a3209e73f1454bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a3209e73f1454bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a3209e73f1454bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a3209e73f1454bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a3209e73f1454bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a3209e73f1454bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a3209e73f1454bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a3209e73f1454bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a3209e73f1454bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a3209e73f1454bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a3209e73f1454bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a3209e73f1454bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a3209e73f1454bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a3209e73f1454bf)]
    fn reference_2a3209e73f1454bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a3209e73f1454bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3147895de1cfabe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3147895DE1CFABE6,
        GROUP_NAME,
        "count_pcre_under_over_3147895de1cfabe6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3147895de1cfabe6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3147895de1cfabe6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3147895de1cfabe6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3147895de1cfabe6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3147895de1cfabe6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3147895de1cfabe6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3147895de1cfabe6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3147895de1cfabe6)]
    #[bench::space_run(args = (8usize), setup = setup_native_3147895de1cfabe6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3147895de1cfabe6)]
    #[bench::alternating(args = (10usize), setup = setup_native_3147895de1cfabe6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3147895de1cfabe6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3147895de1cfabe6)]
    fn native_3147895de1cfabe6(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3147895de1cfabe6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3147895de1cfabe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3147895DE1CFABE6,
        GROUP_NAME,
        "count_rust_under_over_3147895de1cfabe6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3147895de1cfabe6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3147895de1cfabe6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3147895de1cfabe6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3147895de1cfabe6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3147895de1cfabe6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3147895de1cfabe6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3147895de1cfabe6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3147895de1cfabe6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3147895de1cfabe6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3147895de1cfabe6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3147895de1cfabe6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3147895de1cfabe6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3147895de1cfabe6)]
    fn rust_3147895de1cfabe6(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3147895de1cfabe6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3147895de1cfabe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3147895DE1CFABE6,
        GROUP_NAME,
        "count_rust_under_over_3147895de1cfabe6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3147895de1cfabe6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3147895de1cfabe6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3147895de1cfabe6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3147895de1cfabe6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3147895de1cfabe6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3147895de1cfabe6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3147895de1cfabe6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3147895de1cfabe6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3147895de1cfabe6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3147895de1cfabe6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3147895de1cfabe6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3147895de1cfabe6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3147895de1cfabe6)]
    fn reference_3147895de1cfabe6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3147895de1cfabe6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7078b12a663c829f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7078B12A663C829F,
        GROUP_NAME,
        "count_pcre_example_codecity_academy_gam_7078b12a663c829f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7078b12a663c829f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7078b12a663c829f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7078b12a663c829f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7078b12a663c829f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7078b12a663c829f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7078b12a663c829f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7078b12a663c829f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7078b12a663c829f)]
    #[bench::space_run(args = (8usize), setup = setup_native_7078b12a663c829f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7078b12a663c829f)]
    #[bench::alternating(args = (10usize), setup = setup_native_7078b12a663c829f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7078b12a663c829f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7078b12a663c829f)]
    fn native_7078b12a663c829f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7078b12a663c829f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7078b12a663c829f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7078B12A663C829F,
        GROUP_NAME,
        "count_rust_example_codecity_academy_gam_7078b12a663c829f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7078b12a663c829f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7078b12a663c829f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7078b12a663c829f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7078b12a663c829f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7078b12a663c829f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7078b12a663c829f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7078b12a663c829f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7078b12a663c829f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7078b12a663c829f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7078b12a663c829f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7078b12a663c829f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7078b12a663c829f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7078b12a663c829f)]
    fn rust_7078b12a663c829f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7078b12a663c829f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7078b12a663c829f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7078B12A663C829F,
        GROUP_NAME,
        "count_rust_example_codecity_academy_gam_7078b12a663c829f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7078b12a663c829f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7078b12a663c829f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7078b12a663c829f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7078b12a663c829f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7078b12a663c829f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7078b12a663c829f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7078b12a663c829f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7078b12a663c829f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7078b12a663c829f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7078b12a663c829f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7078b12a663c829f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7078b12a663c829f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7078b12a663c829f)]
    fn reference_7078b12a663c829f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7078b12a663c829f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e97a5a68b22dfbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E97A5A68B22DFBD,
        GROUP_NAME,
        "count_rust_ain_created_mine_z_7e97a5a68b22dfbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e97a5a68b22dfbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e97a5a68b22dfbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e97a5a68b22dfbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e97a5a68b22dfbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e97a5a68b22dfbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e97a5a68b22dfbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e97a5a68b22dfbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e97a5a68b22dfbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e97a5a68b22dfbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e97a5a68b22dfbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e97a5a68b22dfbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e97a5a68b22dfbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e97a5a68b22dfbd)]
    fn rust_7e97a5a68b22dfbd(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e97a5a68b22dfbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e97a5a68b22dfbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E97A5A68B22DFBD,
        GROUP_NAME,
        "count_rust_ain_created_mine_z_7e97a5a68b22dfbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e97a5a68b22dfbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e97a5a68b22dfbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e97a5a68b22dfbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e97a5a68b22dfbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e97a5a68b22dfbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e97a5a68b22dfbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e97a5a68b22dfbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e97a5a68b22dfbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e97a5a68b22dfbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e97a5a68b22dfbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e97a5a68b22dfbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e97a5a68b22dfbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e97a5a68b22dfbd)]
    fn reference_7e97a5a68b22dfbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e97a5a68b22dfbd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d97c552a7b9be36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D97C552A7B9BE36,
        GROUP_NAME,
        "count_pcre_count_value_8d97c552a7b9be36"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d97c552a7b9be36)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d97c552a7b9be36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d97c552a7b9be36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d97c552a7b9be36)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d97c552a7b9be36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d97c552a7b9be36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d97c552a7b9be36)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d97c552a7b9be36)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d97c552a7b9be36)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d97c552a7b9be36)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d97c552a7b9be36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d97c552a7b9be36)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d97c552a7b9be36)]
    fn native_8d97c552a7b9be36(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d97c552a7b9be36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d97c552a7b9be36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D97C552A7B9BE36,
        GROUP_NAME,
        "count_rust_count_value_8d97c552a7b9be36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d97c552a7b9be36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d97c552a7b9be36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d97c552a7b9be36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d97c552a7b9be36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d97c552a7b9be36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d97c552a7b9be36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d97c552a7b9be36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d97c552a7b9be36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d97c552a7b9be36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d97c552a7b9be36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d97c552a7b9be36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d97c552a7b9be36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d97c552a7b9be36)]
    fn rust_8d97c552a7b9be36(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d97c552a7b9be36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d97c552a7b9be36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D97C552A7B9BE36,
        GROUP_NAME,
        "count_rust_count_value_8d97c552a7b9be36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d97c552a7b9be36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d97c552a7b9be36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d97c552a7b9be36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d97c552a7b9be36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d97c552a7b9be36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d97c552a7b9be36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d97c552a7b9be36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d97c552a7b9be36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d97c552a7b9be36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d97c552a7b9be36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d97c552a7b9be36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d97c552a7b9be36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d97c552a7b9be36)]
    fn reference_8d97c552a7b9be36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d97c552a7b9be36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_adccd3712d7fc274(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ADCCD3712D7FC274,
        GROUP_NAME,
        "count_rust_ain_watching_tracking_z_adccd3712d7fc274"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_adccd3712d7fc274)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_adccd3712d7fc274)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_adccd3712d7fc274)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_adccd3712d7fc274)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_adccd3712d7fc274)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_adccd3712d7fc274)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_adccd3712d7fc274)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_adccd3712d7fc274)]
    #[bench::space_run(args = (8usize), setup = setup_rust_adccd3712d7fc274)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_adccd3712d7fc274)]
    #[bench::alternating(args = (10usize), setup = setup_rust_adccd3712d7fc274)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_adccd3712d7fc274)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_adccd3712d7fc274)]
    fn rust_adccd3712d7fc274(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_adccd3712d7fc274"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_adccd3712d7fc274(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADCCD3712D7FC274,
        GROUP_NAME,
        "count_rust_ain_watching_tracking_z_adccd3712d7fc274"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_adccd3712d7fc274)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_adccd3712d7fc274)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_adccd3712d7fc274)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_adccd3712d7fc274)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_adccd3712d7fc274)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_adccd3712d7fc274)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_adccd3712d7fc274)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_adccd3712d7fc274)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_adccd3712d7fc274)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_adccd3712d7fc274)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_adccd3712d7fc274)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_adccd3712d7fc274)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_adccd3712d7fc274)]
    fn reference_adccd3712d7fc274(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_adccd3712d7fc274"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c9fa3d6ed55f7bc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C9FA3D6ED55F7BC8,
        GROUP_NAME,
        "count_pcre_text_xml_javascript_c9fa3d6ed55f7bc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c9fa3d6ed55f7bc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c9fa3d6ed55f7bc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c9fa3d6ed55f7bc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c9fa3d6ed55f7bc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c9fa3d6ed55f7bc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c9fa3d6ed55f7bc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c9fa3d6ed55f7bc8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c9fa3d6ed55f7bc8)]
    #[bench::space_run(args = (8usize), setup = setup_native_c9fa3d6ed55f7bc8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c9fa3d6ed55f7bc8)]
    #[bench::alternating(args = (10usize), setup = setup_native_c9fa3d6ed55f7bc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c9fa3d6ed55f7bc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c9fa3d6ed55f7bc8)]
    fn native_c9fa3d6ed55f7bc8(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c9fa3d6ed55f7bc8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9fa3d6ed55f7bc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9FA3D6ED55F7BC8,
        GROUP_NAME,
        "count_rust_text_xml_javascript_c9fa3d6ed55f7bc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9fa3d6ed55f7bc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9fa3d6ed55f7bc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9fa3d6ed55f7bc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9fa3d6ed55f7bc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9fa3d6ed55f7bc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9fa3d6ed55f7bc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9fa3d6ed55f7bc8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9fa3d6ed55f7bc8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9fa3d6ed55f7bc8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9fa3d6ed55f7bc8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9fa3d6ed55f7bc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9fa3d6ed55f7bc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9fa3d6ed55f7bc8)]
    fn rust_c9fa3d6ed55f7bc8(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9fa3d6ed55f7bc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9fa3d6ed55f7bc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9FA3D6ED55F7BC8,
        GROUP_NAME,
        "count_rust_text_xml_javascript_c9fa3d6ed55f7bc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9fa3d6ed55f7bc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9fa3d6ed55f7bc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9fa3d6ed55f7bc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9fa3d6ed55f7bc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9fa3d6ed55f7bc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9fa3d6ed55f7bc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9fa3d6ed55f7bc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9fa3d6ed55f7bc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9fa3d6ed55f7bc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9fa3d6ed55f7bc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9fa3d6ed55f7bc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9fa3d6ed55f7bc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9fa3d6ed55f7bc8)]
    fn reference_c9fa3d6ed55f7bc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9fa3d6ed55f7bc8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0cf2c0475375095f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CF2C0475375095F,
        GROUP_NAME,
        "count_pcre_bye_bad_0cf2c0475375095f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0cf2c0475375095f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0cf2c0475375095f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0cf2c0475375095f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0cf2c0475375095f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0cf2c0475375095f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0cf2c0475375095f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0cf2c0475375095f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0cf2c0475375095f)]
    #[bench::space_run(args = (8usize), setup = setup_native_0cf2c0475375095f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0cf2c0475375095f)]
    #[bench::alternating(args = (10usize), setup = setup_native_0cf2c0475375095f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0cf2c0475375095f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0cf2c0475375095f)]
    fn native_0cf2c0475375095f(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0cf2c0475375095f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0cf2c0475375095f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CF2C0475375095F,
        GROUP_NAME,
        "count_rust_bye_bad_0cf2c0475375095f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0cf2c0475375095f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0cf2c0475375095f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0cf2c0475375095f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0cf2c0475375095f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0cf2c0475375095f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0cf2c0475375095f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0cf2c0475375095f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0cf2c0475375095f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0cf2c0475375095f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0cf2c0475375095f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0cf2c0475375095f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0cf2c0475375095f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0cf2c0475375095f)]
    fn rust_0cf2c0475375095f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0cf2c0475375095f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cf2c0475375095f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CF2C0475375095F,
        GROUP_NAME,
        "count_rust_bye_bad_0cf2c0475375095f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cf2c0475375095f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cf2c0475375095f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cf2c0475375095f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cf2c0475375095f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cf2c0475375095f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cf2c0475375095f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cf2c0475375095f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cf2c0475375095f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cf2c0475375095f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cf2c0475375095f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cf2c0475375095f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cf2c0475375095f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cf2c0475375095f)]
    fn reference_0cf2c0475375095f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cf2c0475375095f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aed03d57d8e277d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AED03D57D8E277D1,
        GROUP_NAME,
        "count_rust_db_table_sequence_aed03d57d8e277d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aed03d57d8e277d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aed03d57d8e277d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aed03d57d8e277d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aed03d57d8e277d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aed03d57d8e277d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aed03d57d8e277d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aed03d57d8e277d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aed03d57d8e277d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aed03d57d8e277d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aed03d57d8e277d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aed03d57d8e277d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aed03d57d8e277d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aed03d57d8e277d1)]
    fn rust_aed03d57d8e277d1(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aed03d57d8e277d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aed03d57d8e277d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AED03D57D8E277D1,
        GROUP_NAME,
        "count_rust_db_table_sequence_aed03d57d8e277d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aed03d57d8e277d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aed03d57d8e277d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aed03d57d8e277d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aed03d57d8e277d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aed03d57d8e277d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aed03d57d8e277d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aed03d57d8e277d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aed03d57d8e277d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aed03d57d8e277d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aed03d57d8e277d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aed03d57d8e277d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aed03d57d8e277d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aed03d57d8e277d1)]
    fn reference_aed03d57d8e277d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aed03d57d8e277d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a22d0d4d25e2717(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A22D0D4D25E2717,
        GROUP_NAME,
        "count_pcre_multipart_related_relative_m_2a22d0d4d25e2717"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a22d0d4d25e2717)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a22d0d4d25e2717)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a22d0d4d25e2717)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a22d0d4d25e2717)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a22d0d4d25e2717)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a22d0d4d25e2717)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a22d0d4d25e2717)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a22d0d4d25e2717)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a22d0d4d25e2717)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a22d0d4d25e2717)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a22d0d4d25e2717)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a22d0d4d25e2717)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a22d0d4d25e2717)]
    fn native_2a22d0d4d25e2717(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a22d0d4d25e2717"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a22d0d4d25e2717(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A22D0D4D25E2717,
        GROUP_NAME,
        "count_rust_multipart_related_relative_m_2a22d0d4d25e2717"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a22d0d4d25e2717)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a22d0d4d25e2717)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a22d0d4d25e2717)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a22d0d4d25e2717)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a22d0d4d25e2717)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a22d0d4d25e2717)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a22d0d4d25e2717)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a22d0d4d25e2717)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a22d0d4d25e2717)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a22d0d4d25e2717)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a22d0d4d25e2717)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a22d0d4d25e2717)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a22d0d4d25e2717)]
    fn rust_2a22d0d4d25e2717(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a22d0d4d25e2717"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a22d0d4d25e2717(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A22D0D4D25E2717,
        GROUP_NAME,
        "count_rust_multipart_related_relative_m_2a22d0d4d25e2717"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a22d0d4d25e2717)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a22d0d4d25e2717)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a22d0d4d25e2717)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a22d0d4d25e2717)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a22d0d4d25e2717)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a22d0d4d25e2717)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a22d0d4d25e2717)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a22d0d4d25e2717)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a22d0d4d25e2717)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a22d0d4d25e2717)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a22d0d4d25e2717)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a22d0d4d25e2717)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a22d0d4d25e2717)]
    fn reference_2a22d0d4d25e2717(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a22d0d4d25e2717"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d62c63afe0fb2204(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D62C63AFE0FB2204,
        GROUP_NAME,
        "count_pcre_raw_content_text_d62c63afe0fb2204"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d62c63afe0fb2204)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d62c63afe0fb2204)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d62c63afe0fb2204)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d62c63afe0fb2204)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d62c63afe0fb2204)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d62c63afe0fb2204)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d62c63afe0fb2204)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d62c63afe0fb2204)]
    #[bench::space_run(args = (8usize), setup = setup_native_d62c63afe0fb2204)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d62c63afe0fb2204)]
    #[bench::alternating(args = (10usize), setup = setup_native_d62c63afe0fb2204)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d62c63afe0fb2204)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d62c63afe0fb2204)]
    fn native_d62c63afe0fb2204(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d62c63afe0fb2204"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d62c63afe0fb2204(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D62C63AFE0FB2204,
        GROUP_NAME,
        "count_rust_raw_content_text_d62c63afe0fb2204"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d62c63afe0fb2204)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d62c63afe0fb2204)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d62c63afe0fb2204)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d62c63afe0fb2204)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d62c63afe0fb2204)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d62c63afe0fb2204)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d62c63afe0fb2204)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d62c63afe0fb2204)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d62c63afe0fb2204)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d62c63afe0fb2204)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d62c63afe0fb2204)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d62c63afe0fb2204)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d62c63afe0fb2204)]
    fn rust_d62c63afe0fb2204(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d62c63afe0fb2204"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d62c63afe0fb2204(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D62C63AFE0FB2204,
        GROUP_NAME,
        "count_rust_raw_content_text_d62c63afe0fb2204"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d62c63afe0fb2204)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d62c63afe0fb2204)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d62c63afe0fb2204)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d62c63afe0fb2204)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d62c63afe0fb2204)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d62c63afe0fb2204)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d62c63afe0fb2204)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d62c63afe0fb2204)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d62c63afe0fb2204)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d62c63afe0fb2204)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d62c63afe0fb2204)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d62c63afe0fb2204)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d62c63afe0fb2204)]
    fn reference_d62c63afe0fb2204(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d62c63afe0fb2204"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15709fc1af522f30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15709FC1AF522F30,
        GROUP_NAME,
        "count_rust_widgeteventsget_action_name_15709fc1af522f30"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15709fc1af522f30)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15709fc1af522f30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15709fc1af522f30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15709fc1af522f30)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15709fc1af522f30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15709fc1af522f30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15709fc1af522f30)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15709fc1af522f30)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15709fc1af522f30)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15709fc1af522f30)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15709fc1af522f30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15709fc1af522f30)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15709fc1af522f30)]
    fn rust_15709fc1af522f30(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15709fc1af522f30"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15709fc1af522f30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15709FC1AF522F30,
        GROUP_NAME,
        "count_rust_widgeteventsget_action_name_15709fc1af522f30"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15709fc1af522f30)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15709fc1af522f30)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15709fc1af522f30)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15709fc1af522f30)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15709fc1af522f30)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15709fc1af522f30)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15709fc1af522f30)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15709fc1af522f30)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15709fc1af522f30)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15709fc1af522f30)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15709fc1af522f30)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15709fc1af522f30)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15709fc1af522f30)]
    fn reference_15709fc1af522f30(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15709fc1af522f30"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96a66d8b255cc5d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96A66D8B255CC5D6,
        GROUP_NAME,
        "count_pcre_multipart_related_relative_m_96a66d8b255cc5d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96a66d8b255cc5d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96a66d8b255cc5d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96a66d8b255cc5d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96a66d8b255cc5d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96a66d8b255cc5d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96a66d8b255cc5d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96a66d8b255cc5d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96a66d8b255cc5d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_96a66d8b255cc5d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96a66d8b255cc5d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_96a66d8b255cc5d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96a66d8b255cc5d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96a66d8b255cc5d6)]
    fn native_96a66d8b255cc5d6(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96a66d8b255cc5d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96a66d8b255cc5d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96A66D8B255CC5D6,
        GROUP_NAME,
        "count_rust_multipart_related_relative_m_96a66d8b255cc5d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96a66d8b255cc5d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96a66d8b255cc5d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96a66d8b255cc5d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96a66d8b255cc5d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96a66d8b255cc5d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96a66d8b255cc5d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96a66d8b255cc5d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96a66d8b255cc5d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96a66d8b255cc5d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96a66d8b255cc5d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96a66d8b255cc5d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96a66d8b255cc5d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96a66d8b255cc5d6)]
    fn rust_96a66d8b255cc5d6(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96a66d8b255cc5d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96a66d8b255cc5d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96A66D8B255CC5D6,
        GROUP_NAME,
        "count_rust_multipart_related_relative_m_96a66d8b255cc5d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96a66d8b255cc5d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96a66d8b255cc5d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96a66d8b255cc5d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96a66d8b255cc5d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96a66d8b255cc5d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96a66d8b255cc5d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96a66d8b255cc5d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96a66d8b255cc5d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96a66d8b255cc5d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96a66d8b255cc5d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96a66d8b255cc5d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96a66d8b255cc5d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96a66d8b255cc5d6)]
    fn reference_96a66d8b255cc5d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96a66d8b255cc5d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_741639f81ae7e59b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_741639F81AE7E59B,
        GROUP_NAME,
        "count_pcre_license_txt_composer_lock_741639f81ae7e59b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_741639f81ae7e59b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_741639f81ae7e59b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_741639f81ae7e59b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_741639f81ae7e59b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_741639f81ae7e59b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_741639f81ae7e59b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_741639f81ae7e59b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_741639f81ae7e59b)]
    #[bench::space_run(args = (8usize), setup = setup_native_741639f81ae7e59b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_741639f81ae7e59b)]
    #[bench::alternating(args = (10usize), setup = setup_native_741639f81ae7e59b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_741639f81ae7e59b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_741639f81ae7e59b)]
    fn native_741639f81ae7e59b(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_741639f81ae7e59b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_741639f81ae7e59b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_741639F81AE7E59B,
        GROUP_NAME,
        "count_rust_license_txt_composer_lock_741639f81ae7e59b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_741639f81ae7e59b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_741639f81ae7e59b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_741639f81ae7e59b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_741639f81ae7e59b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_741639f81ae7e59b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_741639f81ae7e59b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_741639f81ae7e59b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_741639f81ae7e59b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_741639f81ae7e59b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_741639f81ae7e59b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_741639f81ae7e59b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_741639f81ae7e59b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_741639f81ae7e59b)]
    fn rust_741639f81ae7e59b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_741639f81ae7e59b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_741639f81ae7e59b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_741639F81AE7E59B,
        GROUP_NAME,
        "count_rust_license_txt_composer_lock_741639f81ae7e59b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_741639f81ae7e59b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_741639f81ae7e59b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_741639f81ae7e59b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_741639f81ae7e59b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_741639f81ae7e59b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_741639f81ae7e59b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_741639f81ae7e59b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_741639f81ae7e59b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_741639f81ae7e59b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_741639f81ae7e59b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_741639f81ae7e59b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_741639f81ae7e59b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_741639f81ae7e59b)]
    fn reference_741639f81ae7e59b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_741639f81ae7e59b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8cd9566a2868912c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CD9566A2868912C,
        GROUP_NAME,
        "count_pcre_handle_header_uniqueid_secon_8cd9566a2868912c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8cd9566a2868912c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8cd9566a2868912c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8cd9566a2868912c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8cd9566a2868912c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8cd9566a2868912c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8cd9566a2868912c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8cd9566a2868912c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8cd9566a2868912c)]
    #[bench::space_run(args = (8usize), setup = setup_native_8cd9566a2868912c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8cd9566a2868912c)]
    #[bench::alternating(args = (10usize), setup = setup_native_8cd9566a2868912c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8cd9566a2868912c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8cd9566a2868912c)]
    fn native_8cd9566a2868912c(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8cd9566a2868912c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cd9566a2868912c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CD9566A2868912C,
        GROUP_NAME,
        "count_rust_handle_header_uniqueid_secon_8cd9566a2868912c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cd9566a2868912c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cd9566a2868912c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cd9566a2868912c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cd9566a2868912c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cd9566a2868912c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cd9566a2868912c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cd9566a2868912c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cd9566a2868912c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cd9566a2868912c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cd9566a2868912c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cd9566a2868912c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cd9566a2868912c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cd9566a2868912c)]
    fn rust_8cd9566a2868912c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cd9566a2868912c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cd9566a2868912c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CD9566A2868912C,
        GROUP_NAME,
        "count_rust_handle_header_uniqueid_secon_8cd9566a2868912c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cd9566a2868912c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cd9566a2868912c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cd9566a2868912c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cd9566a2868912c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cd9566a2868912c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cd9566a2868912c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cd9566a2868912c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cd9566a2868912c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cd9566a2868912c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cd9566a2868912c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cd9566a2868912c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cd9566a2868912c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cd9566a2868912c)]
    fn reference_8cd9566a2868912c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cd9566a2868912c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4a6a1de15b82dbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4A6A1DE15B82DBF,
        GROUP_NAME,
        "count_pcre_is_contains_matches_regex_f4a6a1de15b82dbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4a6a1de15b82dbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4a6a1de15b82dbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4a6a1de15b82dbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4a6a1de15b82dbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4a6a1de15b82dbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4a6a1de15b82dbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4a6a1de15b82dbf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4a6a1de15b82dbf)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4a6a1de15b82dbf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4a6a1de15b82dbf)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4a6a1de15b82dbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4a6a1de15b82dbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4a6a1de15b82dbf)]
    fn native_f4a6a1de15b82dbf(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4a6a1de15b82dbf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4a6a1de15b82dbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4A6A1DE15B82DBF,
        GROUP_NAME,
        "count_rust_is_contains_matches_regex_f4a6a1de15b82dbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4a6a1de15b82dbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4a6a1de15b82dbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4a6a1de15b82dbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4a6a1de15b82dbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4a6a1de15b82dbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4a6a1de15b82dbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4a6a1de15b82dbf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4a6a1de15b82dbf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4a6a1de15b82dbf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4a6a1de15b82dbf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4a6a1de15b82dbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4a6a1de15b82dbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4a6a1de15b82dbf)]
    fn rust_f4a6a1de15b82dbf(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4a6a1de15b82dbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4a6a1de15b82dbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4A6A1DE15B82DBF,
        GROUP_NAME,
        "count_rust_is_contains_matches_regex_f4a6a1de15b82dbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4a6a1de15b82dbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4a6a1de15b82dbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4a6a1de15b82dbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4a6a1de15b82dbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4a6a1de15b82dbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4a6a1de15b82dbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4a6a1de15b82dbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4a6a1de15b82dbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4a6a1de15b82dbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4a6a1de15b82dbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4a6a1de15b82dbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4a6a1de15b82dbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4a6a1de15b82dbf)]
    fn reference_f4a6a1de15b82dbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4a6a1de15b82dbf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ba73833f3179641(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1BA73833F3179641,
        GROUP_NAME,
        "count_pcre_list_lsub_status_myrights_1ba73833f3179641"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ba73833f3179641)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ba73833f3179641)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ba73833f3179641)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ba73833f3179641)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ba73833f3179641)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ba73833f3179641)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ba73833f3179641)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ba73833f3179641)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ba73833f3179641)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ba73833f3179641)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ba73833f3179641)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ba73833f3179641)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ba73833f3179641)]
    fn native_1ba73833f3179641(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ba73833f3179641"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ba73833f3179641(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1BA73833F3179641,
        GROUP_NAME,
        "count_rust_list_lsub_status_myrights_1ba73833f3179641"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ba73833f3179641)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ba73833f3179641)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ba73833f3179641)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ba73833f3179641)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ba73833f3179641)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ba73833f3179641)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ba73833f3179641)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ba73833f3179641)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ba73833f3179641)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ba73833f3179641)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ba73833f3179641)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ba73833f3179641)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ba73833f3179641)]
    fn rust_1ba73833f3179641(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ba73833f3179641"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ba73833f3179641(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BA73833F3179641,
        GROUP_NAME,
        "count_rust_list_lsub_status_myrights_1ba73833f3179641"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ba73833f3179641)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ba73833f3179641)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ba73833f3179641)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ba73833f3179641)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ba73833f3179641)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ba73833f3179641)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ba73833f3179641)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ba73833f3179641)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ba73833f3179641)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ba73833f3179641)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ba73833f3179641)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ba73833f3179641)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ba73833f3179641)]
    fn reference_1ba73833f3179641(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ba73833f3179641"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ce1993c4df42c92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6CE1993C4DF42C92,
        GROUP_NAME,
        "count_rust_tests_unit_integration_migra_6ce1993c4df42c92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ce1993c4df42c92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ce1993c4df42c92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ce1993c4df42c92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ce1993c4df42c92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ce1993c4df42c92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ce1993c4df42c92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ce1993c4df42c92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ce1993c4df42c92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ce1993c4df42c92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ce1993c4df42c92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ce1993c4df42c92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ce1993c4df42c92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ce1993c4df42c92)]
    fn rust_6ce1993c4df42c92(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ce1993c4df42c92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ce1993c4df42c92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CE1993C4DF42C92,
        GROUP_NAME,
        "count_rust_tests_unit_integration_migra_6ce1993c4df42c92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ce1993c4df42c92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ce1993c4df42c92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ce1993c4df42c92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ce1993c4df42c92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ce1993c4df42c92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ce1993c4df42c92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ce1993c4df42c92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ce1993c4df42c92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ce1993c4df42c92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ce1993c4df42c92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ce1993c4df42c92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ce1993c4df42c92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ce1993c4df42c92)]
    fn reference_6ce1993c4df42c92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ce1993c4df42c92"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d159a620ade96494(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D159A620ADE96494,
        GROUP_NAME,
        "count_pcre_rcube_cache_db_session_d159a620ade96494"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d159a620ade96494)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d159a620ade96494)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d159a620ade96494)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d159a620ade96494)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d159a620ade96494)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d159a620ade96494)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d159a620ade96494)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d159a620ade96494)]
    #[bench::space_run(args = (8usize), setup = setup_native_d159a620ade96494)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d159a620ade96494)]
    #[bench::alternating(args = (10usize), setup = setup_native_d159a620ade96494)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d159a620ade96494)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d159a620ade96494)]
    fn native_d159a620ade96494(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d159a620ade96494"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d159a620ade96494(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D159A620ADE96494,
        GROUP_NAME,
        "count_rust_rcube_cache_db_session_d159a620ade96494"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d159a620ade96494)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d159a620ade96494)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d159a620ade96494)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d159a620ade96494)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d159a620ade96494)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d159a620ade96494)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d159a620ade96494)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d159a620ade96494)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d159a620ade96494)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d159a620ade96494)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d159a620ade96494)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d159a620ade96494)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d159a620ade96494)]
    fn rust_d159a620ade96494(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d159a620ade96494"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d159a620ade96494(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D159A620ADE96494,
        GROUP_NAME,
        "count_rust_rcube_cache_db_session_d159a620ade96494"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d159a620ade96494)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d159a620ade96494)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d159a620ade96494)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d159a620ade96494)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d159a620ade96494)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d159a620ade96494)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d159a620ade96494)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d159a620ade96494)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d159a620ade96494)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d159a620ade96494)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d159a620ade96494)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d159a620ade96494)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d159a620ade96494)]
    fn reference_d159a620ade96494(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d159a620ade96494"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b553ff6191ae217f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B553FF6191AE217F,
        GROUP_NAME,
        "count_pcre_localpart_domain_all_user_b553ff6191ae217f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b553ff6191ae217f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b553ff6191ae217f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b553ff6191ae217f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b553ff6191ae217f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b553ff6191ae217f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b553ff6191ae217f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b553ff6191ae217f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b553ff6191ae217f)]
    #[bench::space_run(args = (8usize), setup = setup_native_b553ff6191ae217f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b553ff6191ae217f)]
    #[bench::alternating(args = (10usize), setup = setup_native_b553ff6191ae217f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b553ff6191ae217f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b553ff6191ae217f)]
    fn native_b553ff6191ae217f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b553ff6191ae217f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b553ff6191ae217f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B553FF6191AE217F,
        GROUP_NAME,
        "count_rust_localpart_domain_all_user_b553ff6191ae217f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b553ff6191ae217f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b553ff6191ae217f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b553ff6191ae217f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b553ff6191ae217f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b553ff6191ae217f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b553ff6191ae217f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b553ff6191ae217f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b553ff6191ae217f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b553ff6191ae217f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b553ff6191ae217f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b553ff6191ae217f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b553ff6191ae217f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b553ff6191ae217f)]
    fn rust_b553ff6191ae217f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b553ff6191ae217f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b553ff6191ae217f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B553FF6191AE217F,
        GROUP_NAME,
        "count_rust_localpart_domain_all_user_b553ff6191ae217f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b553ff6191ae217f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b553ff6191ae217f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b553ff6191ae217f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b553ff6191ae217f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b553ff6191ae217f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b553ff6191ae217f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b553ff6191ae217f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b553ff6191ae217f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b553ff6191ae217f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b553ff6191ae217f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b553ff6191ae217f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b553ff6191ae217f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b553ff6191ae217f)]
    fn reference_b553ff6191ae217f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b553ff6191ae217f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f75a8dee4dea5744(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F75A8DEE4DEA5744,
        GROUP_NAME,
        "count_pcre_mime_anychild_type_subtype_f75a8dee4dea5744"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f75a8dee4dea5744)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f75a8dee4dea5744)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f75a8dee4dea5744)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f75a8dee4dea5744)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f75a8dee4dea5744)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f75a8dee4dea5744)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f75a8dee4dea5744)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f75a8dee4dea5744)]
    #[bench::space_run(args = (8usize), setup = setup_native_f75a8dee4dea5744)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f75a8dee4dea5744)]
    #[bench::alternating(args = (10usize), setup = setup_native_f75a8dee4dea5744)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f75a8dee4dea5744)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f75a8dee4dea5744)]
    fn native_f75a8dee4dea5744(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f75a8dee4dea5744"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f75a8dee4dea5744(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F75A8DEE4DEA5744,
        GROUP_NAME,
        "count_rust_mime_anychild_type_subtype_f75a8dee4dea5744"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f75a8dee4dea5744)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f75a8dee4dea5744)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f75a8dee4dea5744)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f75a8dee4dea5744)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f75a8dee4dea5744)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f75a8dee4dea5744)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f75a8dee4dea5744)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f75a8dee4dea5744)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f75a8dee4dea5744)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f75a8dee4dea5744)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f75a8dee4dea5744)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f75a8dee4dea5744)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f75a8dee4dea5744)]
    fn rust_f75a8dee4dea5744(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f75a8dee4dea5744"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f75a8dee4dea5744(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F75A8DEE4DEA5744,
        GROUP_NAME,
        "count_rust_mime_anychild_type_subtype_f75a8dee4dea5744"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f75a8dee4dea5744)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f75a8dee4dea5744)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f75a8dee4dea5744)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f75a8dee4dea5744)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f75a8dee4dea5744)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f75a8dee4dea5744)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f75a8dee4dea5744)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f75a8dee4dea5744)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f75a8dee4dea5744)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f75a8dee4dea5744)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f75a8dee4dea5744)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f75a8dee4dea5744)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f75a8dee4dea5744)]
    fn reference_f75a8dee4dea5744(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f75a8dee4dea5744"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8f53b845a565f046(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8F53B845A565F046,
        GROUP_NAME,
        "count_pcre_git_cache_bin_logs_8f53b845a565f046"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8f53b845a565f046)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f53b845a565f046)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f53b845a565f046)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f53b845a565f046)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f53b845a565f046)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f53b845a565f046)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f53b845a565f046)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f53b845a565f046)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f53b845a565f046)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f53b845a565f046)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f53b845a565f046)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f53b845a565f046)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f53b845a565f046)]
    fn native_8f53b845a565f046(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f53b845a565f046"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f53b845a565f046(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F53B845A565F046,
        GROUP_NAME,
        "count_rust_git_cache_bin_logs_8f53b845a565f046"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f53b845a565f046)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f53b845a565f046)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f53b845a565f046)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f53b845a565f046)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f53b845a565f046)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f53b845a565f046)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f53b845a565f046)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f53b845a565f046)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f53b845a565f046)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f53b845a565f046)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f53b845a565f046)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f53b845a565f046)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f53b845a565f046)]
    fn rust_8f53b845a565f046(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f53b845a565f046"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f53b845a565f046(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F53B845A565F046,
        GROUP_NAME,
        "count_rust_git_cache_bin_logs_8f53b845a565f046"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f53b845a565f046)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f53b845a565f046)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f53b845a565f046)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f53b845a565f046)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f53b845a565f046)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f53b845a565f046)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f53b845a565f046)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f53b845a565f046)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f53b845a565f046)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f53b845a565f046)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f53b845a565f046)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f53b845a565f046)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f53b845a565f046)]
    fn reference_8f53b845a565f046(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f53b845a565f046"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0d8107ac434c62b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0D8107AC434C62B4,
        GROUP_NAME,
        "count_pcre_border_normal_rounded_double_0d8107ac434c62b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0d8107ac434c62b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0d8107ac434c62b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0d8107ac434c62b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0d8107ac434c62b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0d8107ac434c62b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0d8107ac434c62b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0d8107ac434c62b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0d8107ac434c62b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_0d8107ac434c62b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0d8107ac434c62b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_0d8107ac434c62b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0d8107ac434c62b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0d8107ac434c62b4)]
    fn native_0d8107ac434c62b4(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0d8107ac434c62b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d8107ac434c62b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D8107AC434C62B4,
        GROUP_NAME,
        "count_rust_border_normal_rounded_double_0d8107ac434c62b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d8107ac434c62b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d8107ac434c62b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d8107ac434c62b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d8107ac434c62b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d8107ac434c62b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d8107ac434c62b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d8107ac434c62b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d8107ac434c62b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d8107ac434c62b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d8107ac434c62b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d8107ac434c62b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d8107ac434c62b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d8107ac434c62b4)]
    fn rust_0d8107ac434c62b4(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d8107ac434c62b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d8107ac434c62b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D8107AC434C62B4,
        GROUP_NAME,
        "count_rust_border_normal_rounded_double_0d8107ac434c62b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d8107ac434c62b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d8107ac434c62b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d8107ac434c62b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d8107ac434c62b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d8107ac434c62b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d8107ac434c62b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d8107ac434c62b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d8107ac434c62b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d8107ac434c62b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d8107ac434c62b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d8107ac434c62b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d8107ac434c62b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d8107ac434c62b4)]
    fn reference_0d8107ac434c62b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d8107ac434c62b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_315e3d21eaf43747(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_315E3D21EAF43747,
        GROUP_NAME,
        "count_pcre_image_png_jpg_jpeg_315e3d21eaf43747"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_315e3d21eaf43747)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_315e3d21eaf43747)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_315e3d21eaf43747)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_315e3d21eaf43747)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_315e3d21eaf43747)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_315e3d21eaf43747)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_315e3d21eaf43747)]
    #[bench::zero_run(args = (7usize), setup = setup_native_315e3d21eaf43747)]
    #[bench::space_run(args = (8usize), setup = setup_native_315e3d21eaf43747)]
    #[bench::newline_run(args = (9usize), setup = setup_native_315e3d21eaf43747)]
    #[bench::alternating(args = (10usize), setup = setup_native_315e3d21eaf43747)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_315e3d21eaf43747)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_315e3d21eaf43747)]
    fn native_315e3d21eaf43747(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_315e3d21eaf43747"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_315e3d21eaf43747(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_315E3D21EAF43747,
        GROUP_NAME,
        "count_rust_image_png_jpg_jpeg_315e3d21eaf43747"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_315e3d21eaf43747)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_315e3d21eaf43747)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_315e3d21eaf43747)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_315e3d21eaf43747)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_315e3d21eaf43747)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_315e3d21eaf43747)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_315e3d21eaf43747)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_315e3d21eaf43747)]
    #[bench::space_run(args = (8usize), setup = setup_rust_315e3d21eaf43747)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_315e3d21eaf43747)]
    #[bench::alternating(args = (10usize), setup = setup_rust_315e3d21eaf43747)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_315e3d21eaf43747)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_315e3d21eaf43747)]
    fn rust_315e3d21eaf43747(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_315e3d21eaf43747"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_315e3d21eaf43747(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_315E3D21EAF43747,
        GROUP_NAME,
        "count_rust_image_png_jpg_jpeg_315e3d21eaf43747"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_315e3d21eaf43747)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_315e3d21eaf43747)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_315e3d21eaf43747)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_315e3d21eaf43747)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_315e3d21eaf43747)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_315e3d21eaf43747)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_315e3d21eaf43747)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_315e3d21eaf43747)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_315e3d21eaf43747)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_315e3d21eaf43747)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_315e3d21eaf43747)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_315e3d21eaf43747)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_315e3d21eaf43747)]
    fn reference_315e3d21eaf43747(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_315e3d21eaf43747"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32ce70e905e8f50c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32CE70E905E8F50C,
        GROUP_NAME,
        "count_pcre_http_www_nice_libopenraw_32ce70e905e8f50c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32ce70e905e8f50c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32ce70e905e8f50c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32ce70e905e8f50c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32ce70e905e8f50c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32ce70e905e8f50c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32ce70e905e8f50c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32ce70e905e8f50c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32ce70e905e8f50c)]
    #[bench::space_run(args = (8usize), setup = setup_native_32ce70e905e8f50c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32ce70e905e8f50c)]
    #[bench::alternating(args = (10usize), setup = setup_native_32ce70e905e8f50c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32ce70e905e8f50c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32ce70e905e8f50c)]
    fn native_32ce70e905e8f50c(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32ce70e905e8f50c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32ce70e905e8f50c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32CE70E905E8F50C,
        GROUP_NAME,
        "count_rust_http_www_nice_libopenraw_32ce70e905e8f50c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32ce70e905e8f50c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32ce70e905e8f50c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32ce70e905e8f50c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32ce70e905e8f50c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32ce70e905e8f50c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32ce70e905e8f50c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32ce70e905e8f50c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32ce70e905e8f50c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32ce70e905e8f50c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32ce70e905e8f50c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32ce70e905e8f50c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32ce70e905e8f50c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32ce70e905e8f50c)]
    fn rust_32ce70e905e8f50c(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32ce70e905e8f50c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32ce70e905e8f50c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32CE70E905E8F50C,
        GROUP_NAME,
        "count_rust_http_www_nice_libopenraw_32ce70e905e8f50c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32ce70e905e8f50c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32ce70e905e8f50c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32ce70e905e8f50c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32ce70e905e8f50c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32ce70e905e8f50c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32ce70e905e8f50c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32ce70e905e8f50c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32ce70e905e8f50c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32ce70e905e8f50c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32ce70e905e8f50c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32ce70e905e8f50c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32ce70e905e8f50c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32ce70e905e8f50c)]
    fn reference_32ce70e905e8f50c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32ce70e905e8f50c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a23e59b3117519e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A23E59B3117519E,
        GROUP_NAME,
        "count_pcre_possibly_false_null_9a23e59b3117519e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a23e59b3117519e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a23e59b3117519e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a23e59b3117519e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a23e59b3117519e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a23e59b3117519e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a23e59b3117519e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a23e59b3117519e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a23e59b3117519e)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a23e59b3117519e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a23e59b3117519e)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a23e59b3117519e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a23e59b3117519e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a23e59b3117519e)]
    fn native_9a23e59b3117519e(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a23e59b3117519e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a23e59b3117519e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A23E59B3117519E,
        GROUP_NAME,
        "count_rust_possibly_false_null_9a23e59b3117519e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a23e59b3117519e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a23e59b3117519e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a23e59b3117519e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a23e59b3117519e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a23e59b3117519e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a23e59b3117519e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a23e59b3117519e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a23e59b3117519e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a23e59b3117519e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a23e59b3117519e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a23e59b3117519e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a23e59b3117519e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a23e59b3117519e)]
    fn rust_9a23e59b3117519e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a23e59b3117519e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a23e59b3117519e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A23E59B3117519E,
        GROUP_NAME,
        "count_rust_possibly_false_null_9a23e59b3117519e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a23e59b3117519e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a23e59b3117519e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a23e59b3117519e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a23e59b3117519e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a23e59b3117519e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a23e59b3117519e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a23e59b3117519e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a23e59b3117519e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a23e59b3117519e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a23e59b3117519e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a23e59b3117519e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a23e59b3117519e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a23e59b3117519e)]
    fn reference_9a23e59b3117519e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a23e59b3117519e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33889a0d1de0cb27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33889A0D1DE0CB27,
        GROUP_NAME,
        "count_pcre_https_sourceforge_sf_33889a0d1de0cb27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33889a0d1de0cb27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33889a0d1de0cb27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33889a0d1de0cb27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33889a0d1de0cb27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33889a0d1de0cb27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33889a0d1de0cb27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33889a0d1de0cb27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33889a0d1de0cb27)]
    #[bench::space_run(args = (8usize), setup = setup_native_33889a0d1de0cb27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33889a0d1de0cb27)]
    #[bench::alternating(args = (10usize), setup = setup_native_33889a0d1de0cb27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33889a0d1de0cb27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33889a0d1de0cb27)]
    fn native_33889a0d1de0cb27(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33889a0d1de0cb27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33889a0d1de0cb27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33889A0D1DE0CB27,
        GROUP_NAME,
        "count_rust_https_sourceforge_sf_33889a0d1de0cb27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33889a0d1de0cb27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33889a0d1de0cb27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33889a0d1de0cb27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33889a0d1de0cb27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33889a0d1de0cb27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33889a0d1de0cb27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33889a0d1de0cb27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33889a0d1de0cb27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33889a0d1de0cb27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33889a0d1de0cb27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33889a0d1de0cb27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33889a0d1de0cb27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33889a0d1de0cb27)]
    fn rust_33889a0d1de0cb27(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33889a0d1de0cb27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33889a0d1de0cb27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33889A0D1DE0CB27,
        GROUP_NAME,
        "count_rust_https_sourceforge_sf_33889a0d1de0cb27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33889a0d1de0cb27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33889a0d1de0cb27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33889a0d1de0cb27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33889a0d1de0cb27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33889a0d1de0cb27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33889a0d1de0cb27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33889a0d1de0cb27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33889a0d1de0cb27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33889a0d1de0cb27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33889a0d1de0cb27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33889a0d1de0cb27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33889a0d1de0cb27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33889a0d1de0cb27)]
    fn reference_33889a0d1de0cb27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33889a0d1de0cb27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0aa18bb8cbd6c727(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0AA18BB8CBD6C727,
        GROUP_NAME,
        "count_rust_https_www_youtube_com_0aa18bb8cbd6c727"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0aa18bb8cbd6c727)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0aa18bb8cbd6c727)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0aa18bb8cbd6c727)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0aa18bb8cbd6c727)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0aa18bb8cbd6c727)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0aa18bb8cbd6c727)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0aa18bb8cbd6c727)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0aa18bb8cbd6c727)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0aa18bb8cbd6c727)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0aa18bb8cbd6c727)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0aa18bb8cbd6c727)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0aa18bb8cbd6c727)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0aa18bb8cbd6c727)]
    fn rust_0aa18bb8cbd6c727(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0aa18bb8cbd6c727"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0aa18bb8cbd6c727(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AA18BB8CBD6C727,
        GROUP_NAME,
        "count_rust_https_www_youtube_com_0aa18bb8cbd6c727"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0aa18bb8cbd6c727)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0aa18bb8cbd6c727)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0aa18bb8cbd6c727)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0aa18bb8cbd6c727)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0aa18bb8cbd6c727)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0aa18bb8cbd6c727)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0aa18bb8cbd6c727)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0aa18bb8cbd6c727)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0aa18bb8cbd6c727)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0aa18bb8cbd6c727)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0aa18bb8cbd6c727)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0aa18bb8cbd6c727)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0aa18bb8cbd6c727)]
    fn reference_0aa18bb8cbd6c727(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0aa18bb8cbd6c727"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64be706d11a42c67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64BE706D11A42C67,
        GROUP_NAME,
        "count_pcre_https_clips_twitch_tv_64be706d11a42c67"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64be706d11a42c67)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64be706d11a42c67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64be706d11a42c67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64be706d11a42c67)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64be706d11a42c67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64be706d11a42c67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64be706d11a42c67)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64be706d11a42c67)]
    #[bench::space_run(args = (8usize), setup = setup_native_64be706d11a42c67)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64be706d11a42c67)]
    #[bench::alternating(args = (10usize), setup = setup_native_64be706d11a42c67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64be706d11a42c67)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64be706d11a42c67)]
    fn native_64be706d11a42c67(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64be706d11a42c67"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64be706d11a42c67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64BE706D11A42C67,
        GROUP_NAME,
        "count_rust_https_clips_twitch_tv_64be706d11a42c67"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64be706d11a42c67)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64be706d11a42c67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64be706d11a42c67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64be706d11a42c67)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64be706d11a42c67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64be706d11a42c67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64be706d11a42c67)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64be706d11a42c67)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64be706d11a42c67)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64be706d11a42c67)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64be706d11a42c67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64be706d11a42c67)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64be706d11a42c67)]
    fn rust_64be706d11a42c67(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64be706d11a42c67"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64be706d11a42c67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64BE706D11A42C67,
        GROUP_NAME,
        "count_rust_https_clips_twitch_tv_64be706d11a42c67"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64be706d11a42c67)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64be706d11a42c67)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64be706d11a42c67)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64be706d11a42c67)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64be706d11a42c67)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64be706d11a42c67)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64be706d11a42c67)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64be706d11a42c67)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64be706d11a42c67)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64be706d11a42c67)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64be706d11a42c67)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64be706d11a42c67)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64be706d11a42c67)]
    fn reference_64be706d11a42c67(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64be706d11a42c67"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c38ecdaf0fc28a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C38ECDAF0FC28A1,
        GROUP_NAME,
        "count_pcre_data_image_png_jpe_0c38ecdaf0fc28a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c38ecdaf0fc28a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c38ecdaf0fc28a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c38ecdaf0fc28a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c38ecdaf0fc28a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c38ecdaf0fc28a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c38ecdaf0fc28a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c38ecdaf0fc28a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c38ecdaf0fc28a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c38ecdaf0fc28a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c38ecdaf0fc28a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c38ecdaf0fc28a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c38ecdaf0fc28a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c38ecdaf0fc28a1)]
    fn native_0c38ecdaf0fc28a1(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c38ecdaf0fc28a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c38ecdaf0fc28a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C38ECDAF0FC28A1,
        GROUP_NAME,
        "count_rust_data_image_png_jpe_0c38ecdaf0fc28a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c38ecdaf0fc28a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c38ecdaf0fc28a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c38ecdaf0fc28a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c38ecdaf0fc28a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c38ecdaf0fc28a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c38ecdaf0fc28a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c38ecdaf0fc28a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c38ecdaf0fc28a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c38ecdaf0fc28a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c38ecdaf0fc28a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c38ecdaf0fc28a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c38ecdaf0fc28a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c38ecdaf0fc28a1)]
    fn rust_0c38ecdaf0fc28a1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c38ecdaf0fc28a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c38ecdaf0fc28a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C38ECDAF0FC28A1,
        GROUP_NAME,
        "count_rust_data_image_png_jpe_0c38ecdaf0fc28a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c38ecdaf0fc28a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c38ecdaf0fc28a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c38ecdaf0fc28a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c38ecdaf0fc28a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c38ecdaf0fc28a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c38ecdaf0fc28a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c38ecdaf0fc28a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c38ecdaf0fc28a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c38ecdaf0fc28a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c38ecdaf0fc28a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c38ecdaf0fc28a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c38ecdaf0fc28a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c38ecdaf0fc28a1)]
    fn reference_0c38ecdaf0fc28a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c38ecdaf0fc28a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_859c01f3bf941d0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_859C01F3BF941D0C,
        GROUP_NAME,
        "count_rust_amicrosoft_onedrive_wsl_z_859c01f3bf941d0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_859c01f3bf941d0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_859c01f3bf941d0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_859c01f3bf941d0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_859c01f3bf941d0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_859c01f3bf941d0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_859c01f3bf941d0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_859c01f3bf941d0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_859c01f3bf941d0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_859c01f3bf941d0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_859c01f3bf941d0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_859c01f3bf941d0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_859c01f3bf941d0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_859c01f3bf941d0c)]
    fn rust_859c01f3bf941d0c(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_859c01f3bf941d0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_859c01f3bf941d0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_859C01F3BF941D0C,
        GROUP_NAME,
        "count_rust_amicrosoft_onedrive_wsl_z_859c01f3bf941d0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_859c01f3bf941d0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_859c01f3bf941d0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_859c01f3bf941d0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_859c01f3bf941d0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_859c01f3bf941d0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_859c01f3bf941d0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_859c01f3bf941d0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_859c01f3bf941d0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_859c01f3bf941d0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_859c01f3bf941d0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_859c01f3bf941d0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_859c01f3bf941d0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_859c01f3bf941d0c)]
    fn reference_859c01f3bf941d0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_859c01f3bf941d0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24f3eee4fcc79a46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24F3EEE4FCC79A46,
        GROUP_NAME,
        "count_rust_ahttps_rubygems_org_download_24f3eee4fcc79a46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24f3eee4fcc79a46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24f3eee4fcc79a46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24f3eee4fcc79a46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24f3eee4fcc79a46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24f3eee4fcc79a46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24f3eee4fcc79a46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24f3eee4fcc79a46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24f3eee4fcc79a46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24f3eee4fcc79a46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24f3eee4fcc79a46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24f3eee4fcc79a46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24f3eee4fcc79a46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24f3eee4fcc79a46)]
    fn rust_24f3eee4fcc79a46(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24f3eee4fcc79a46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24f3eee4fcc79a46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24F3EEE4FCC79A46,
        GROUP_NAME,
        "count_rust_ahttps_rubygems_org_download_24f3eee4fcc79a46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24f3eee4fcc79a46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24f3eee4fcc79a46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24f3eee4fcc79a46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24f3eee4fcc79a46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24f3eee4fcc79a46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24f3eee4fcc79a46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24f3eee4fcc79a46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24f3eee4fcc79a46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24f3eee4fcc79a46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24f3eee4fcc79a46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24f3eee4fcc79a46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24f3eee4fcc79a46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24f3eee4fcc79a46)]
    fn reference_24f3eee4fcc79a46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24f3eee4fcc79a46"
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
                criterion::BenchmarkId::new(NATIVE_2A3209E73F1454BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a3209e73f1454bf(regime);
                    bencher.iter(|| native_2a3209e73f1454bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A3209E73F1454BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a3209e73f1454bf(regime);
                    bencher.iter(|| rust_2a3209e73f1454bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A3209E73F1454BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a3209e73f1454bf(regime);
                    bencher.iter(|| reference_2a3209e73f1454bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3147895DE1CFABE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3147895de1cfabe6(regime);
                    bencher.iter(|| native_3147895de1cfabe6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3147895DE1CFABE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3147895de1cfabe6(regime);
                    bencher.iter(|| rust_3147895de1cfabe6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3147895DE1CFABE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3147895de1cfabe6(regime);
                    bencher.iter(|| reference_3147895de1cfabe6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7078B12A663C829F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7078b12a663c829f(regime);
                    bencher.iter(|| native_7078b12a663c829f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7078B12A663C829F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7078b12a663c829f(regime);
                    bencher.iter(|| rust_7078b12a663c829f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7078B12A663C829F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7078b12a663c829f(regime);
                    bencher.iter(|| reference_7078b12a663c829f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E97A5A68B22DFBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e97a5a68b22dfbd(regime);
                    bencher.iter(|| rust_7e97a5a68b22dfbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E97A5A68B22DFBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e97a5a68b22dfbd(regime);
                    bencher.iter(|| reference_7e97a5a68b22dfbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D97C552A7B9BE36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d97c552a7b9be36(regime);
                    bencher.iter(|| native_8d97c552a7b9be36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D97C552A7B9BE36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d97c552a7b9be36(regime);
                    bencher.iter(|| rust_8d97c552a7b9be36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D97C552A7B9BE36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d97c552a7b9be36(regime);
                    bencher.iter(|| reference_8d97c552a7b9be36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADCCD3712D7FC274.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_adccd3712d7fc274(regime);
                    bencher.iter(|| rust_adccd3712d7fc274(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADCCD3712D7FC274.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_adccd3712d7fc274(regime);
                    bencher.iter(|| reference_adccd3712d7fc274(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C9FA3D6ED55F7BC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c9fa3d6ed55f7bc8(regime);
                    bencher.iter(|| native_c9fa3d6ed55f7bc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9FA3D6ED55F7BC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9fa3d6ed55f7bc8(regime);
                    bencher.iter(|| rust_c9fa3d6ed55f7bc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9FA3D6ED55F7BC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9fa3d6ed55f7bc8(regime);
                    bencher.iter(|| reference_c9fa3d6ed55f7bc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CF2C0475375095F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0cf2c0475375095f(regime);
                    bencher.iter(|| native_0cf2c0475375095f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CF2C0475375095F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0cf2c0475375095f(regime);
                    bencher.iter(|| rust_0cf2c0475375095f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CF2C0475375095F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cf2c0475375095f(regime);
                    bencher.iter(|| reference_0cf2c0475375095f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AED03D57D8E277D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aed03d57d8e277d1(regime);
                    bencher.iter(|| rust_aed03d57d8e277d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AED03D57D8E277D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aed03d57d8e277d1(regime);
                    bencher.iter(|| reference_aed03d57d8e277d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A22D0D4D25E2717.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a22d0d4d25e2717(regime);
                    bencher.iter(|| native_2a22d0d4d25e2717(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A22D0D4D25E2717.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a22d0d4d25e2717(regime);
                    bencher.iter(|| rust_2a22d0d4d25e2717(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A22D0D4D25E2717.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a22d0d4d25e2717(regime);
                    bencher.iter(|| reference_2a22d0d4d25e2717(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D62C63AFE0FB2204.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d62c63afe0fb2204(regime);
                    bencher.iter(|| native_d62c63afe0fb2204(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D62C63AFE0FB2204.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d62c63afe0fb2204(regime);
                    bencher.iter(|| rust_d62c63afe0fb2204(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D62C63AFE0FB2204.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d62c63afe0fb2204(regime);
                    bencher.iter(|| reference_d62c63afe0fb2204(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15709FC1AF522F30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15709fc1af522f30(regime);
                    bencher.iter(|| rust_15709fc1af522f30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15709FC1AF522F30.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15709fc1af522f30(regime);
                    bencher.iter(|| reference_15709fc1af522f30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96A66D8B255CC5D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96a66d8b255cc5d6(regime);
                    bencher.iter(|| native_96a66d8b255cc5d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96A66D8B255CC5D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96a66d8b255cc5d6(regime);
                    bencher.iter(|| rust_96a66d8b255cc5d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96A66D8B255CC5D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96a66d8b255cc5d6(regime);
                    bencher.iter(|| reference_96a66d8b255cc5d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_741639F81AE7E59B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_741639f81ae7e59b(regime);
                    bencher.iter(|| native_741639f81ae7e59b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_741639F81AE7E59B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_741639f81ae7e59b(regime);
                    bencher.iter(|| rust_741639f81ae7e59b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_741639F81AE7E59B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_741639f81ae7e59b(regime);
                    bencher.iter(|| reference_741639f81ae7e59b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8CD9566A2868912C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8cd9566a2868912c(regime);
                    bencher.iter(|| native_8cd9566a2868912c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CD9566A2868912C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cd9566a2868912c(regime);
                    bencher.iter(|| rust_8cd9566a2868912c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CD9566A2868912C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cd9566a2868912c(regime);
                    bencher.iter(|| reference_8cd9566a2868912c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4A6A1DE15B82DBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4a6a1de15b82dbf(regime);
                    bencher.iter(|| native_f4a6a1de15b82dbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4A6A1DE15B82DBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4a6a1de15b82dbf(regime);
                    bencher.iter(|| rust_f4a6a1de15b82dbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4A6A1DE15B82DBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4a6a1de15b82dbf(regime);
                    bencher.iter(|| reference_f4a6a1de15b82dbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1BA73833F3179641.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ba73833f3179641(regime);
                    bencher.iter(|| native_1ba73833f3179641(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BA73833F3179641.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ba73833f3179641(regime);
                    bencher.iter(|| rust_1ba73833f3179641(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BA73833F3179641.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ba73833f3179641(regime);
                    bencher.iter(|| reference_1ba73833f3179641(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CE1993C4DF42C92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ce1993c4df42c92(regime);
                    bencher.iter(|| rust_6ce1993c4df42c92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CE1993C4DF42C92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ce1993c4df42c92(regime);
                    bencher.iter(|| reference_6ce1993c4df42c92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D159A620ADE96494.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d159a620ade96494(regime);
                    bencher.iter(|| native_d159a620ade96494(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D159A620ADE96494.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d159a620ade96494(regime);
                    bencher.iter(|| rust_d159a620ade96494(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D159A620ADE96494.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d159a620ade96494(regime);
                    bencher.iter(|| reference_d159a620ade96494(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B553FF6191AE217F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b553ff6191ae217f(regime);
                    bencher.iter(|| native_b553ff6191ae217f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B553FF6191AE217F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b553ff6191ae217f(regime);
                    bencher.iter(|| rust_b553ff6191ae217f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B553FF6191AE217F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b553ff6191ae217f(regime);
                    bencher.iter(|| reference_b553ff6191ae217f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F75A8DEE4DEA5744.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f75a8dee4dea5744(regime);
                    bencher.iter(|| native_f75a8dee4dea5744(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F75A8DEE4DEA5744.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f75a8dee4dea5744(regime);
                    bencher.iter(|| rust_f75a8dee4dea5744(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F75A8DEE4DEA5744.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f75a8dee4dea5744(regime);
                    bencher.iter(|| reference_f75a8dee4dea5744(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8F53B845A565F046.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f53b845a565f046(regime);
                    bencher.iter(|| native_8f53b845a565f046(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F53B845A565F046.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f53b845a565f046(regime);
                    bencher.iter(|| rust_8f53b845a565f046(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F53B845A565F046.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f53b845a565f046(regime);
                    bencher.iter(|| reference_8f53b845a565f046(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0D8107AC434C62B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0d8107ac434c62b4(regime);
                    bencher.iter(|| native_0d8107ac434c62b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D8107AC434C62B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d8107ac434c62b4(regime);
                    bencher.iter(|| rust_0d8107ac434c62b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D8107AC434C62B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d8107ac434c62b4(regime);
                    bencher.iter(|| reference_0d8107ac434c62b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_315E3D21EAF43747.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_315e3d21eaf43747(regime);
                    bencher.iter(|| native_315e3d21eaf43747(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_315E3D21EAF43747.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_315e3d21eaf43747(regime);
                    bencher.iter(|| rust_315e3d21eaf43747(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_315E3D21EAF43747.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_315e3d21eaf43747(regime);
                    bencher.iter(|| reference_315e3d21eaf43747(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32CE70E905E8F50C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32ce70e905e8f50c(regime);
                    bencher.iter(|| native_32ce70e905e8f50c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32CE70E905E8F50C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32ce70e905e8f50c(regime);
                    bencher.iter(|| rust_32ce70e905e8f50c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32CE70E905E8F50C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32ce70e905e8f50c(regime);
                    bencher.iter(|| reference_32ce70e905e8f50c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A23E59B3117519E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a23e59b3117519e(regime);
                    bencher.iter(|| native_9a23e59b3117519e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A23E59B3117519E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a23e59b3117519e(regime);
                    bencher.iter(|| rust_9a23e59b3117519e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A23E59B3117519E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a23e59b3117519e(regime);
                    bencher.iter(|| reference_9a23e59b3117519e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33889A0D1DE0CB27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33889a0d1de0cb27(regime);
                    bencher.iter(|| native_33889a0d1de0cb27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33889A0D1DE0CB27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33889a0d1de0cb27(regime);
                    bencher.iter(|| rust_33889a0d1de0cb27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33889A0D1DE0CB27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33889a0d1de0cb27(regime);
                    bencher.iter(|| reference_33889a0d1de0cb27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0AA18BB8CBD6C727.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0aa18bb8cbd6c727(regime);
                    bencher.iter(|| rust_0aa18bb8cbd6c727(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AA18BB8CBD6C727.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0aa18bb8cbd6c727(regime);
                    bencher.iter(|| reference_0aa18bb8cbd6c727(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64BE706D11A42C67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64be706d11a42c67(regime);
                    bencher.iter(|| native_64be706d11a42c67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64BE706D11A42C67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64be706d11a42c67(regime);
                    bencher.iter(|| rust_64be706d11a42c67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64BE706D11A42C67.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64be706d11a42c67(regime);
                    bencher.iter(|| reference_64be706d11a42c67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C38ECDAF0FC28A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c38ecdaf0fc28a1(regime);
                    bencher.iter(|| native_0c38ecdaf0fc28a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C38ECDAF0FC28A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c38ecdaf0fc28a1(regime);
                    bencher.iter(|| rust_0c38ecdaf0fc28a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C38ECDAF0FC28A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c38ecdaf0fc28a1(regime);
                    bencher.iter(|| reference_0c38ecdaf0fc28a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_859C01F3BF941D0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_859c01f3bf941d0c(regime);
                    bencher.iter(|| rust_859c01f3bf941d0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_859C01F3BF941D0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_859c01f3bf941d0c(regime);
                    bencher.iter(|| reference_859c01f3bf941d0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24F3EEE4FCC79A46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24f3eee4fcc79a46(regime);
                    bencher.iter(|| rust_24f3eee4fcc79a46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24F3EEE4FCC79A46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24f3eee4fcc79a46(regime);
                    bencher.iter(|| reference_24f3eee4fcc79a46(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_2A3209E73F1454BF , RUST_2A3209E73F1454BF , REFERENCE_2A3209E73F1454BF , NATIVE_3147895DE1CFABE6 , RUST_3147895DE1CFABE6 , REFERENCE_3147895DE1CFABE6 , NATIVE_7078B12A663C829F , RUST_7078B12A663C829F , REFERENCE_7078B12A663C829F , RUST_7E97A5A68B22DFBD , REFERENCE_7E97A5A68B22DFBD , NATIVE_8D97C552A7B9BE36 , RUST_8D97C552A7B9BE36 , REFERENCE_8D97C552A7B9BE36 , RUST_ADCCD3712D7FC274 , REFERENCE_ADCCD3712D7FC274 , NATIVE_C9FA3D6ED55F7BC8 , RUST_C9FA3D6ED55F7BC8 , REFERENCE_C9FA3D6ED55F7BC8 , NATIVE_0CF2C0475375095F , RUST_0CF2C0475375095F , REFERENCE_0CF2C0475375095F , RUST_AED03D57D8E277D1 , REFERENCE_AED03D57D8E277D1 , NATIVE_2A22D0D4D25E2717 , RUST_2A22D0D4D25E2717 , REFERENCE_2A22D0D4D25E2717 , NATIVE_D62C63AFE0FB2204 , RUST_D62C63AFE0FB2204 , REFERENCE_D62C63AFE0FB2204 , RUST_15709FC1AF522F30 , REFERENCE_15709FC1AF522F30 , NATIVE_96A66D8B255CC5D6 , RUST_96A66D8B255CC5D6 , REFERENCE_96A66D8B255CC5D6 , NATIVE_741639F81AE7E59B , RUST_741639F81AE7E59B , REFERENCE_741639F81AE7E59B , NATIVE_8CD9566A2868912C , RUST_8CD9566A2868912C , REFERENCE_8CD9566A2868912C , NATIVE_F4A6A1DE15B82DBF , RUST_F4A6A1DE15B82DBF , REFERENCE_F4A6A1DE15B82DBF , NATIVE_1BA73833F3179641 , RUST_1BA73833F3179641 , REFERENCE_1BA73833F3179641 , RUST_6CE1993C4DF42C92 , REFERENCE_6CE1993C4DF42C92 , NATIVE_D159A620ADE96494 , RUST_D159A620ADE96494 , REFERENCE_D159A620ADE96494 , NATIVE_B553FF6191AE217F , RUST_B553FF6191AE217F , REFERENCE_B553FF6191AE217F , NATIVE_F75A8DEE4DEA5744 , RUST_F75A8DEE4DEA5744 , REFERENCE_F75A8DEE4DEA5744 , NATIVE_8F53B845A565F046 , RUST_8F53B845A565F046 , REFERENCE_8F53B845A565F046 , NATIVE_0D8107AC434C62B4 , RUST_0D8107AC434C62B4 , REFERENCE_0D8107AC434C62B4 , NATIVE_315E3D21EAF43747 , RUST_315E3D21EAF43747 , REFERENCE_315E3D21EAF43747 , NATIVE_32CE70E905E8F50C , RUST_32CE70E905E8F50C , REFERENCE_32CE70E905E8F50C , NATIVE_9A23E59B3117519E , RUST_9A23E59B3117519E , REFERENCE_9A23E59B3117519E , NATIVE_33889A0D1DE0CB27 , RUST_33889A0D1DE0CB27 , REFERENCE_33889A0D1DE0CB27 , RUST_0AA18BB8CBD6C727 , REFERENCE_0AA18BB8CBD6C727 , NATIVE_64BE706D11A42C67 , RUST_64BE706D11A42C67 , REFERENCE_64BE706D11A42C67 , NATIVE_0C38ECDAF0FC28A1 , RUST_0C38ECDAF0FC28A1 , REFERENCE_0C38ECDAF0FC28A1 , RUST_859C01F3BF941D0C , REFERENCE_859C01F3BF941D0C , RUST_24F3EEE4FCC79A46 , REFERENCE_24F3EEE4FCC79A46] , } , } ,);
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
