//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_unicode_anchored_004";
regexity::regex!(Native0, "^\\s*skip\\s*(?:[-:]\\s*)?(.+)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\s*skip\\s*(?:[-:]\\s*)?(.+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^((?P<scheme>[^:\\/?#]+):)?(\\/\\/(?P<authority>[^\\/?#]*))?(?P<path>[^?#]*)(\\?(?P<query>[^#]*))?(#(?P<fragment>.*))?$",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^((?P<scheme>[^:\\/?#]+):)?(\\/\\/(?P<authority>[^\\/?#]*))?(?P<path>[^?#]*)(\\?(?P<query>[^#]*))?(#(?P<fragment>.*))?$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(([0-9]{4})(-[0-9]{4})?)?.*$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(([0-9]{4})(-[0-9]{4})?)?.*$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^(.+\\.)?([^\\.]+)$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(.+\\.)?([^\\.]+)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^(\\d+\\.x-)?(\\d+)\\..*$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(\\d+\\.x-)?(\\d+)\\..*$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(?<scheme>(?:[^:/?#]+):)?(?<authority>//(?:[^/?#]*))?(?<path>[^?#]*)(?:\\?(?<query>[^#]*))?(?:#(?<fragment>.*))?$",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(?<scheme>(?:[^:/?#]+):)?(?<authority>//(?:[^/?#]*))?(?<path>[^?#]*)(?:\\?(?<query>[^#]*))?(?:#(?<fragment>.*))?$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\A([^/]*\\.)?Jenkinsfile(\\.[^/]*)?\\z",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\A([^/]*\\.)?Jenkinsfile(\\.[^/]*)?\\z",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(([[:alpha:]][[:alnum:]+.-]*)?:)?//(.*)$",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^(([[:alpha:]][[:alnum:]+.-]*)?:)?//(.*)$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(NATURAL\\s+)?((LEFT|RIGHT|FULL)\\s+)?((INNER|OUTER)\\s+)?JOIN$",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^(NATURAL\\s+)?((LEFT|RIGHT|FULL)\\s+)?((INNER|OUTER)\\s+)?JOIN$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(\\{0\\}.+\\|)?(\\{1\\}.+\\|)(\\[0,inf\\[.+)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(\\{0\\}.+\\|)?(\\{1\\}.+\\|)(\\[0,inf\\[.+)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(item\\d+\\.)?(N|FN|ORG|ADR|NOTE|TITLE|CATEGORIES)(;|$)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(item\\d+\\.)?(N|FN|ORG|ADR|NOTE|TITLE|CATEGORIES)(;|$)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(https?:)?//(drive\\.google\\.com)/file/d/(?<key>[\\w-]*)/.+$",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(https?:)?//(drive\\.google\\.com)/file/d/(?<key>[\\w-]*)/.+$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^(https?:)?//[^/]+(/?.*)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(https?:)?//[^/]+(/?.*)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(https?:)?//.+\\.(png|jpg|jpeg|gif|bmp|tif|tiff|webp|avif)(\\?.*)?$",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(https?:)?//.+\\.(png|jpg|jpeg|gif|bmp|tif|tiff|webp|avif)(\\?.*)?$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(https?:)?//.*\\.(mov|mp4|webm|ogv)(\\?.*)?$",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(https?:)?//.*\\.(mov|mp4|webm|ogv)(\\?.*)?$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(https?:)?//.*\\.(mp3|ogg|opus|wav|m4a)(\\?.*)?$",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^(https?:)?//.*\\.(mp3|ogg|opus|wav|m4a)(\\?.*)?$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(https?:)?//.*\\.pdf(\\?.*)?$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(https?:)?//.*\\.pdf(\\?.*)?$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(?:([a-z]++)\\|)?([\\w-]++|\\*)$",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(?:([a-z]++)\\|)?([\\w-]++|\\*)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(?:([^/]+)/)?([^/]+)$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(?:([^/]+)/)?([^/]+)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(?:([^\\@:]+)\\@)?([^:]+):", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(?:([^\\@:]+)\\@)?([^:]+):", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(?:(?P<scheme>[^:\\/?#]+):)?(:?\\/\\/(?P<authority>[^\\/?#]*))?(?P<path>[^?#]*)(?:\\?(?P<query>[^#]*))?(?:#(?P<fragment>.*))?$",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^(?:(?P<scheme>[^:\\/?#]+):)?(:?\\/\\/(?P<authority>[^\\/?#]*))?(?P<path>[^?#]*)(?:\\?(?P<query>[^#]*))?(?:#(?P<fragment>.*))?$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(?:([^:]*)\\:)?\\/\\/(.+)$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(?:([^:]*)\\:)?\\/\\/(.+)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(?:(ssl|tls):\\/\\/)?(.+?)(?::(\\d+))?$",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(?:(ssl|tls):\\/\\/)?(.+?)(?::(\\d+))?$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(?:\\w+\\:{2})?on[A-Z]{1}[\\w+]*$",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(?:\\w+\\:{2})?on[A-Z]{1}[\\w+]*$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(?:.*\\.)?([^.]*(?:.{2,4})?\\..{2,3})$",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^(?:.*\\.)?([^.]*(?:.{2,4})?\\..{2,3})$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(?:https?:)?//www\\.google(?:\\.(?:\\w{2,}))+/maps",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^(?:https?:)?//www\\.google(?:\\.(?:\\w{2,}))+/maps",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(?:https?:)?//maps\\.google(?:\\.(?:\\w{2,}))+/maps\\?",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(?:https?:)?//maps\\.google(?:\\.(?:\\w{2,}))+/maps\\?",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(?:https?:)?//www\\.google(?:\\.(?:\\w{2,}))+/maps[^@]+@(?<lon>-?[\\d.]+),(?<lat>-?[\\d.]+),(?:\\d+)a,(?<zoom>[\\d.]+)y,(?<heading>[\\d.]+)h,(?<pitch>[\\d.]+)t.+?data=.*?!1s(?<pano>[^!]{22})",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^(?:https?:)?//www\\.google(?:\\.(?:\\w{2,}))+/maps[^@]+@(?<lon>-?[\\d.]+),(?<lat>-?[\\d.]+),(?:\\d+)a,(?<zoom>[\\d.]+)y,(?<heading>[\\d.]+)h,(?<pitch>[\\d.]+)t.+?data=.*?!1s(?<pano>[^!]{22})",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(?:https?:)?//www\\.google(?:\\.(?:\\w{2,}))+/maps/d/(?:edit|viewer|embed)\\?mid=.+$",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^(?:https?:)?//www\\.google(?:\\.(?:\\w{2,}))+/maps/d/(?:edit|viewer|embed)\\?mid=.+$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^(?:https?://(?:[\\w.-]+\\.)*[\\w.-]+(?::\\d+)?)?/events/(?<event_name_slug>[a-z0-9-]+)/(?<event_variation_slug>[a-z0-9-]+)(?:[/?#]|\\z)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^(?:https?://(?:[\\w.-]+\\.)*[\\w.-]+(?::\\d+)?)?/events/(?<event_name_slug>[a-z0-9-]+)/(?<event_variation_slug>[a-z0-9-]+)(?:[/?#]|\\z)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^[-+]?(\\d+(\\.\\d*)?|\\.\\d+)([eE][-+]?\\d+)?$",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^[-+]?(\\d+(\\.\\d*)?|\\.\\d+)([eE][-+]?\\d+)?$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^v?(\\d+(?:\\.\\d+)+)$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^v?(\\d+(?:\\.\\d+)+)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12246usize,
        id: "040c5286a7ba1095",
        pattern: "^\\s*skip\\s*(?:[-:]\\s*)?(.+)",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/Runner/Phpt/TestCase.php",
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
        index: 8789usize,
        id: "f8d78173a17cc4a8",
        pattern: "^((?P<scheme>[^:\\/?#]+):)?(\\/\\/(?P<authority>[^\\/?#]*))?(?P<path>[^?#]*)(\\?(?P<query>[^#]*))?(#(?P<fragment>.*))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/Requests/src/Iri.php",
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
        index: 8797usize,
        id: "11f634072439d575",
        pattern: "^(([0-9]{4})(-[0-9]{4})?)?.*$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Squiz/Sniffs/Commenting/FileCommentSniff.php",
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
        index: 8955usize,
        id: "62bb6f8195e66700",
        pattern: "^(.+\\.)?([^\\.]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/includes/install.core.inc",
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
        index: 9993usize,
        id: "ce05188e74c9c6db",
        pattern: "^(\\d+\\.x-)?(\\d+)\\..*$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/update/update.compare.inc",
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
        index: 9379usize,
        id: "9bb49bce5cd3f51c",
        pattern: "^(?<scheme>(?:[^:/?#]+):)?(?<authority>//(?:[^/?#]*))?(?<path>[^?#]*)(?:\\?(?<query>[^#]*))?(?:#(?<fragment>.*))?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util.rb",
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
        index: 7033usize,
        id: "476ed0900b53a302",
        pattern: "\\A([^/]*\\.)?Jenkinsfile(\\.[^/]*)?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/file_detector.rb",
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
        index: 8801usize,
        id: "bbf747ee38ae584d",
        pattern: "^(([[:alpha:]][[:alnum:]+.-]*)?:)?//(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/UrlHelper.php",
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
        index: 9576usize,
        id: "0c7d246d99622299",
        pattern: "^(NATURAL\\s+)?((LEFT|RIGHT|FULL)\\s+)?((INNER|OUTER)\\s+)?JOIN$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/DB_query_builder.php",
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
        index: 10093usize,
        id: "f9e264b223eec24a",
        pattern: "^(\\{0\\}.+\\|)?(\\{1\\}.+\\|)(\\[0,inf\\[.+)",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/System/Snippet/SnippetValidator.php",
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
        index: 10211usize,
        id: "8cba3a3c58fa04ff",
        pattern: "^(item\\d+\\.)?(N|FN|ORG|ADR|NOTE|TITLE|CATEGORIES)(;|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_vcard.php",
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
        index: 10165usize,
        id: "afa728ed715e1908",
        pattern: "^(https?:)?//(drive\\.google\\.com)/file/d/(?<key>[\\w-]*)/.+$",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/google_drive_onebox.rb",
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
        index: 10170usize,
        id: "941e555f3af17836",
        pattern: "^(https?:)?//[^/]+(/?.*)",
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
        index: 10169usize,
        id: "eaa59cc62d60b3ed",
        pattern: "^(https?:)?//.+\\.(png|jpg|jpeg|gif|bmp|tif|tiff|webp|avif)(\\?.*)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/image_onebox.rb",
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
        index: 10166usize,
        id: "1d8be615011f2ca7",
        pattern: "^(https?:)?//.*\\.(mov|mp4|webm|ogv)(\\?.*)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/video_onebox.rb",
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
        index: 10167usize,
        id: "0a69dbf0518dc07b",
        pattern: "^(https?:)?//.*\\.(mp3|ogg|opus|wav|m4a)(\\?.*)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/audio_onebox.rb",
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
        index: 10168usize,
        id: "453ec15de214be7e",
        pattern: "^(https?:)?//.*\\.pdf(\\?.*)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/pdf_onebox.rb",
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
        index: 9040usize,
        id: "84357a4bf6e8b5cc",
        pattern: "^(?:([a-z]++)\\|)?([\\w-]++|\\*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/CssSelector/Parser/Shortcut/ElementParser.php",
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
        index: 9037usize,
        id: "e8e019e2d8a8223b",
        pattern: "^(?:([^/]+)/)?([^/]+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/provider/package/portage.rb",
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
        index: 9039usize,
        id: "5ce4d2f74e01c4a0",
        pattern: "^(?:([^\\@:]+)\\@)?([^:]+):",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsimport.perl",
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
        index: 9034usize,
        id: "b42e9bb060b863ae",
        pattern: "^(?:(?P<scheme>[^:\\/?#]+):)?(:?\\/\\/(?P<authority>[^\\/?#]*))?(?P<path>[^?#]*)(?:\\?(?P<query>[^#]*))?(?:#(?P<fragment>.*))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/SimplePie/src/IRI.php",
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
        index: 9038usize,
        id: "ad6ddd9ece0721d9",
        pattern: "^(?:([^:]*)\\:)?\\/\\/(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Form_validation.php",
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
        index: 9045usize,
        id: "4b39461fa152d0f8",
        pattern: "^(?:(ssl|tls):\\/\\/)?(.+?)(?::(\\d+))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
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
        index: 9228usize,
        id: "c2d873bb4976c698",
        pattern: "^(?:\\w+\\:{2})?on[A-Z]{1}[\\w+]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/classes/controller/HasAjaxRequests.php",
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
        index: 9057usize,
        id: "32996c8bbc80f47f",
        pattern: "^(?:.*\\.)?([^.]*(?:.{2,4})?\\..{2,3})$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Cookie.php",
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
        index: 9275usize,
        id: "a56eafe0696760a2",
        pattern: "^(?:https?:)?//www\\.google(?:\\.(?:\\w{2,}))+/maps",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/google_maps_onebox.rb",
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
        index: 9274usize,
        id: "aca9ec3b316a313b",
        pattern: "^(?:https?:)?//maps\\.google(?:\\.(?:\\w{2,}))+/maps\\?",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/google_maps_onebox.rb",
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
        index: 9277usize,
        id: "e26e387a5e5994c6",
        pattern: "^(?:https?:)?//www\\.google(?:\\.(?:\\w{2,}))+/maps[^@]+@(?<lon>-?[\\d.]+),(?<lat>-?[\\d.]+),(?:\\d+)a,(?<zoom>[\\d.]+)y,(?<heading>[\\d.]+)h,(?<pitch>[\\d.]+)t.+?data=.*?!1s(?<pano>[^!]{22})",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/google_maps_onebox.rb",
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
        index: 9276usize,
        id: "c32d35cd3717dd8a",
        pattern: "^(?:https?:)?//www\\.google(?:\\.(?:\\w{2,}))+/maps/d/(?:edit|viewer|embed)\\?mid=.+$",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/google_maps_onebox.rb",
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
        index: 9279usize,
        id: "996f8b0dd5f412b3",
        pattern: "^(?:https?://(?:[\\w.-]+\\.)*[\\w.-]+(?::\\d+)?)?/events/(?<event_name_slug>[a-z0-9-]+)/(?<event_variation_slug>[a-z0-9-]+)(?:[/?#]|\\z)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/event_tag.rb",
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
        index: 10988usize,
        id: "c5314fda7bab291f",
        pattern: "^[-+]?(\\d+(\\.\\d*)?|\\.\\d+)([eE][-+]?\\d+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_config.php",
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
        index: 12918usize,
        id: "ca1ec35337c966ce",
        pattern: "^v?(\\d+(?:\\.\\d+)+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/livecheck/strategy/crate.rb",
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
    fn setup_rust_040c5286a7ba1095(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_040C5286A7BA1095,
        GROUP_NAME,
        "count_rust_s_skip_s_s_040c5286a7ba1095"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_040c5286a7ba1095)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_040c5286a7ba1095)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_040c5286a7ba1095)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_040c5286a7ba1095)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_040c5286a7ba1095)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_040c5286a7ba1095)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_040c5286a7ba1095)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_040c5286a7ba1095)]
    #[bench::space_run(args = (8usize), setup = setup_rust_040c5286a7ba1095)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_040c5286a7ba1095)]
    #[bench::alternating(args = (10usize), setup = setup_rust_040c5286a7ba1095)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_040c5286a7ba1095)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_040c5286a7ba1095)]
    fn rust_040c5286a7ba1095(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_040c5286a7ba1095"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_040c5286a7ba1095(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_040C5286A7BA1095,
        GROUP_NAME,
        "count_rust_s_skip_s_s_040c5286a7ba1095"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_040c5286a7ba1095)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_040c5286a7ba1095)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_040c5286a7ba1095)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_040c5286a7ba1095)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_040c5286a7ba1095)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_040c5286a7ba1095)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_040c5286a7ba1095)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_040c5286a7ba1095)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_040c5286a7ba1095)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_040c5286a7ba1095)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_040c5286a7ba1095)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_040c5286a7ba1095)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_040c5286a7ba1095)]
    fn reference_040c5286a7ba1095(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_040c5286a7ba1095"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8d78173a17cc4a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8D78173A17CC4A8,
        GROUP_NAME,
        "count_pcre_p_scheme_p_authority_f8d78173a17cc4a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8d78173a17cc4a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8d78173a17cc4a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8d78173a17cc4a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8d78173a17cc4a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8d78173a17cc4a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8d78173a17cc4a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8d78173a17cc4a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8d78173a17cc4a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8d78173a17cc4a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8d78173a17cc4a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8d78173a17cc4a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8d78173a17cc4a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8d78173a17cc4a8)]
    fn native_f8d78173a17cc4a8(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8d78173a17cc4a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8d78173a17cc4a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8D78173A17CC4A8,
        GROUP_NAME,
        "count_rust_p_scheme_p_authority_f8d78173a17cc4a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8d78173a17cc4a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8d78173a17cc4a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8d78173a17cc4a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8d78173a17cc4a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8d78173a17cc4a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8d78173a17cc4a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8d78173a17cc4a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8d78173a17cc4a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8d78173a17cc4a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8d78173a17cc4a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8d78173a17cc4a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8d78173a17cc4a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8d78173a17cc4a8)]
    fn rust_f8d78173a17cc4a8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8d78173a17cc4a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8d78173a17cc4a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8D78173A17CC4A8,
        GROUP_NAME,
        "count_rust_p_scheme_p_authority_f8d78173a17cc4a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8d78173a17cc4a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8d78173a17cc4a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8d78173a17cc4a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8d78173a17cc4a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8d78173a17cc4a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8d78173a17cc4a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8d78173a17cc4a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8d78173a17cc4a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8d78173a17cc4a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8d78173a17cc4a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8d78173a17cc4a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8d78173a17cc4a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8d78173a17cc4a8)]
    fn reference_f8d78173a17cc4a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8d78173a17cc4a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11f634072439d575(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11F634072439D575,
        GROUP_NAME,
        "count_pcre_0_9_4_0_11f634072439d575"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11f634072439d575)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11f634072439d575)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11f634072439d575)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11f634072439d575)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11f634072439d575)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11f634072439d575)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11f634072439d575)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11f634072439d575)]
    #[bench::space_run(args = (8usize), setup = setup_native_11f634072439d575)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11f634072439d575)]
    #[bench::alternating(args = (10usize), setup = setup_native_11f634072439d575)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11f634072439d575)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11f634072439d575)]
    fn native_11f634072439d575(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11f634072439d575"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11f634072439d575(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11F634072439D575,
        GROUP_NAME,
        "count_rust_0_9_4_0_11f634072439d575"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11f634072439d575)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11f634072439d575)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11f634072439d575)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11f634072439d575)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11f634072439d575)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11f634072439d575)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11f634072439d575)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11f634072439d575)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11f634072439d575)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11f634072439d575)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11f634072439d575)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11f634072439d575)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11f634072439d575)]
    fn rust_11f634072439d575(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11f634072439d575"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11f634072439d575(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11F634072439D575,
        GROUP_NAME,
        "count_rust_0_9_4_0_11f634072439d575"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11f634072439d575)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11f634072439d575)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11f634072439d575)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11f634072439d575)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11f634072439d575)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11f634072439d575)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11f634072439d575)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11f634072439d575)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11f634072439d575)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11f634072439d575)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11f634072439d575)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11f634072439d575)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11f634072439d575)]
    fn reference_11f634072439d575(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11f634072439d575"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62bb6f8195e66700(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62BB6F8195E66700,
        GROUP_NAME,
        "count_pcre_pattern_62bb6f8195e66700"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62bb6f8195e66700)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62bb6f8195e66700)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62bb6f8195e66700)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62bb6f8195e66700)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62bb6f8195e66700)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62bb6f8195e66700)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62bb6f8195e66700)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62bb6f8195e66700)]
    #[bench::space_run(args = (8usize), setup = setup_native_62bb6f8195e66700)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62bb6f8195e66700)]
    #[bench::alternating(args = (10usize), setup = setup_native_62bb6f8195e66700)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62bb6f8195e66700)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62bb6f8195e66700)]
    fn native_62bb6f8195e66700(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62bb6f8195e66700"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62bb6f8195e66700(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62BB6F8195E66700,
        GROUP_NAME,
        "count_rust_pattern_62bb6f8195e66700"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62bb6f8195e66700)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62bb6f8195e66700)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62bb6f8195e66700)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62bb6f8195e66700)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62bb6f8195e66700)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62bb6f8195e66700)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62bb6f8195e66700)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62bb6f8195e66700)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62bb6f8195e66700)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62bb6f8195e66700)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62bb6f8195e66700)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62bb6f8195e66700)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62bb6f8195e66700)]
    fn rust_62bb6f8195e66700(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62bb6f8195e66700"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62bb6f8195e66700(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62BB6F8195E66700,
        GROUP_NAME,
        "count_rust_pattern_62bb6f8195e66700"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62bb6f8195e66700)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62bb6f8195e66700)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62bb6f8195e66700)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62bb6f8195e66700)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62bb6f8195e66700)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62bb6f8195e66700)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62bb6f8195e66700)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62bb6f8195e66700)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62bb6f8195e66700)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62bb6f8195e66700)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62bb6f8195e66700)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62bb6f8195e66700)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62bb6f8195e66700)]
    fn reference_62bb6f8195e66700(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62bb6f8195e66700"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce05188e74c9c6db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE05188E74C9C6DB,
        GROUP_NAME,
        "count_pcre_d_x_d_ce05188e74c9c6db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce05188e74c9c6db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce05188e74c9c6db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce05188e74c9c6db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce05188e74c9c6db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce05188e74c9c6db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce05188e74c9c6db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce05188e74c9c6db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce05188e74c9c6db)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce05188e74c9c6db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce05188e74c9c6db)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce05188e74c9c6db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce05188e74c9c6db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce05188e74c9c6db)]
    fn native_ce05188e74c9c6db(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce05188e74c9c6db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce05188e74c9c6db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CE05188E74C9C6DB, GROUP_NAME, "count_rust_d_x_d_ce05188e74c9c6db")]
    #[bench::empty(args = (0usize), setup = setup_rust_ce05188e74c9c6db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce05188e74c9c6db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce05188e74c9c6db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce05188e74c9c6db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce05188e74c9c6db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce05188e74c9c6db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce05188e74c9c6db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce05188e74c9c6db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce05188e74c9c6db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce05188e74c9c6db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce05188e74c9c6db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce05188e74c9c6db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce05188e74c9c6db)]
    fn rust_ce05188e74c9c6db(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce05188e74c9c6db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce05188e74c9c6db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE05188E74C9C6DB,
        GROUP_NAME,
        "count_rust_d_x_d_ce05188e74c9c6db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce05188e74c9c6db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce05188e74c9c6db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce05188e74c9c6db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce05188e74c9c6db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce05188e74c9c6db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce05188e74c9c6db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce05188e74c9c6db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce05188e74c9c6db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce05188e74c9c6db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce05188e74c9c6db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce05188e74c9c6db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce05188e74c9c6db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce05188e74c9c6db)]
    fn reference_ce05188e74c9c6db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce05188e74c9c6db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9bb49bce5cd3f51c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9BB49BCE5CD3F51C,
        GROUP_NAME,
        "count_pcre_scheme_authority_path_query_9bb49bce5cd3f51c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9bb49bce5cd3f51c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9bb49bce5cd3f51c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9bb49bce5cd3f51c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9bb49bce5cd3f51c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9bb49bce5cd3f51c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9bb49bce5cd3f51c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9bb49bce5cd3f51c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9bb49bce5cd3f51c)]
    #[bench::space_run(args = (8usize), setup = setup_native_9bb49bce5cd3f51c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9bb49bce5cd3f51c)]
    #[bench::alternating(args = (10usize), setup = setup_native_9bb49bce5cd3f51c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9bb49bce5cd3f51c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9bb49bce5cd3f51c)]
    fn native_9bb49bce5cd3f51c(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9bb49bce5cd3f51c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9bb49bce5cd3f51c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9BB49BCE5CD3F51C,
        GROUP_NAME,
        "count_rust_scheme_authority_path_query_9bb49bce5cd3f51c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9bb49bce5cd3f51c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9bb49bce5cd3f51c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9bb49bce5cd3f51c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9bb49bce5cd3f51c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9bb49bce5cd3f51c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9bb49bce5cd3f51c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9bb49bce5cd3f51c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9bb49bce5cd3f51c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9bb49bce5cd3f51c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9bb49bce5cd3f51c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9bb49bce5cd3f51c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9bb49bce5cd3f51c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9bb49bce5cd3f51c)]
    fn rust_9bb49bce5cd3f51c(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9bb49bce5cd3f51c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9bb49bce5cd3f51c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BB49BCE5CD3F51C,
        GROUP_NAME,
        "count_rust_scheme_authority_path_query_9bb49bce5cd3f51c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9bb49bce5cd3f51c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9bb49bce5cd3f51c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9bb49bce5cd3f51c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9bb49bce5cd3f51c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9bb49bce5cd3f51c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9bb49bce5cd3f51c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9bb49bce5cd3f51c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9bb49bce5cd3f51c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9bb49bce5cd3f51c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9bb49bce5cd3f51c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9bb49bce5cd3f51c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9bb49bce5cd3f51c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9bb49bce5cd3f51c)]
    fn reference_9bb49bce5cd3f51c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9bb49bce5cd3f51c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_476ed0900b53a302(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_476ED0900B53A302,
        GROUP_NAME,
        "count_pcre_a_jenkinsfile_z_476ed0900b53a302"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_476ed0900b53a302)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_476ed0900b53a302)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_476ed0900b53a302)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_476ed0900b53a302)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_476ed0900b53a302)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_476ed0900b53a302)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_476ed0900b53a302)]
    #[bench::zero_run(args = (7usize), setup = setup_native_476ed0900b53a302)]
    #[bench::space_run(args = (8usize), setup = setup_native_476ed0900b53a302)]
    #[bench::newline_run(args = (9usize), setup = setup_native_476ed0900b53a302)]
    #[bench::alternating(args = (10usize), setup = setup_native_476ed0900b53a302)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_476ed0900b53a302)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_476ed0900b53a302)]
    fn native_476ed0900b53a302(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_476ed0900b53a302"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_476ed0900b53a302(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_476ED0900B53A302,
        GROUP_NAME,
        "count_rust_a_jenkinsfile_z_476ed0900b53a302"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_476ed0900b53a302)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_476ed0900b53a302)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_476ed0900b53a302)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_476ed0900b53a302)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_476ed0900b53a302)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_476ed0900b53a302)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_476ed0900b53a302)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_476ed0900b53a302)]
    #[bench::space_run(args = (8usize), setup = setup_rust_476ed0900b53a302)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_476ed0900b53a302)]
    #[bench::alternating(args = (10usize), setup = setup_rust_476ed0900b53a302)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_476ed0900b53a302)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_476ed0900b53a302)]
    fn rust_476ed0900b53a302(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_476ed0900b53a302"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_476ed0900b53a302(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_476ED0900B53A302,
        GROUP_NAME,
        "count_rust_a_jenkinsfile_z_476ed0900b53a302"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_476ed0900b53a302)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_476ed0900b53a302)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_476ed0900b53a302)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_476ed0900b53a302)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_476ed0900b53a302)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_476ed0900b53a302)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_476ed0900b53a302)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_476ed0900b53a302)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_476ed0900b53a302)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_476ed0900b53a302)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_476ed0900b53a302)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_476ed0900b53a302)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_476ed0900b53a302)]
    fn reference_476ed0900b53a302(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_476ed0900b53a302"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bbf747ee38ae584d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BBF747EE38AE584D,
        GROUP_NAME,
        "count_pcre_alpha_alnum_bbf747ee38ae584d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bbf747ee38ae584d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bbf747ee38ae584d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bbf747ee38ae584d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bbf747ee38ae584d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bbf747ee38ae584d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bbf747ee38ae584d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bbf747ee38ae584d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bbf747ee38ae584d)]
    #[bench::space_run(args = (8usize), setup = setup_native_bbf747ee38ae584d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bbf747ee38ae584d)]
    #[bench::alternating(args = (10usize), setup = setup_native_bbf747ee38ae584d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bbf747ee38ae584d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bbf747ee38ae584d)]
    fn native_bbf747ee38ae584d(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bbf747ee38ae584d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbf747ee38ae584d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBF747EE38AE584D,
        GROUP_NAME,
        "count_rust_alpha_alnum_bbf747ee38ae584d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbf747ee38ae584d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbf747ee38ae584d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbf747ee38ae584d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbf747ee38ae584d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbf747ee38ae584d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbf747ee38ae584d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbf747ee38ae584d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbf747ee38ae584d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbf747ee38ae584d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbf747ee38ae584d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbf747ee38ae584d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbf747ee38ae584d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbf747ee38ae584d)]
    fn rust_bbf747ee38ae584d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbf747ee38ae584d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbf747ee38ae584d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBF747EE38AE584D,
        GROUP_NAME,
        "count_rust_alpha_alnum_bbf747ee38ae584d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbf747ee38ae584d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbf747ee38ae584d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbf747ee38ae584d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbf747ee38ae584d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbf747ee38ae584d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbf747ee38ae584d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbf747ee38ae584d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbf747ee38ae584d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbf747ee38ae584d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbf747ee38ae584d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbf747ee38ae584d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbf747ee38ae584d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbf747ee38ae584d)]
    fn reference_bbf747ee38ae584d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbf747ee38ae584d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c7d246d99622299(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C7D246D99622299,
        GROUP_NAME,
        "count_pcre_natural_s_left_right_0c7d246d99622299"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c7d246d99622299)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c7d246d99622299)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c7d246d99622299)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c7d246d99622299)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c7d246d99622299)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c7d246d99622299)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c7d246d99622299)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c7d246d99622299)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c7d246d99622299)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c7d246d99622299)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c7d246d99622299)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c7d246d99622299)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c7d246d99622299)]
    fn native_0c7d246d99622299(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c7d246d99622299"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c7d246d99622299(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C7D246D99622299,
        GROUP_NAME,
        "count_rust_natural_s_left_right_0c7d246d99622299"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c7d246d99622299)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c7d246d99622299)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c7d246d99622299)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c7d246d99622299)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c7d246d99622299)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c7d246d99622299)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c7d246d99622299)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c7d246d99622299)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c7d246d99622299)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c7d246d99622299)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c7d246d99622299)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c7d246d99622299)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c7d246d99622299)]
    fn rust_0c7d246d99622299(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c7d246d99622299"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c7d246d99622299(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C7D246D99622299,
        GROUP_NAME,
        "count_rust_natural_s_left_right_0c7d246d99622299"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c7d246d99622299)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c7d246d99622299)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c7d246d99622299)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c7d246d99622299)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c7d246d99622299)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c7d246d99622299)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c7d246d99622299)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c7d246d99622299)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c7d246d99622299)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c7d246d99622299)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c7d246d99622299)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c7d246d99622299)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c7d246d99622299)]
    fn reference_0c7d246d99622299(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c7d246d99622299"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9e264b223eec24a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9E264B223EEC24A,
        GROUP_NAME,
        "count_rust_0_1_0_inf_f9e264b223eec24a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9e264b223eec24a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9e264b223eec24a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9e264b223eec24a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9e264b223eec24a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9e264b223eec24a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9e264b223eec24a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9e264b223eec24a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9e264b223eec24a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9e264b223eec24a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9e264b223eec24a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9e264b223eec24a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9e264b223eec24a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9e264b223eec24a)]
    fn rust_f9e264b223eec24a(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9e264b223eec24a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9e264b223eec24a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9E264B223EEC24A,
        GROUP_NAME,
        "count_rust_0_1_0_inf_f9e264b223eec24a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9e264b223eec24a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9e264b223eec24a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9e264b223eec24a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9e264b223eec24a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9e264b223eec24a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9e264b223eec24a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9e264b223eec24a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9e264b223eec24a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9e264b223eec24a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9e264b223eec24a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9e264b223eec24a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9e264b223eec24a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9e264b223eec24a)]
    fn reference_f9e264b223eec24a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9e264b223eec24a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8cba3a3c58fa04ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CBA3A3C58FA04FF,
        GROUP_NAME,
        "count_pcre_item_d_n_fn_8cba3a3c58fa04ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8cba3a3c58fa04ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8cba3a3c58fa04ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8cba3a3c58fa04ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8cba3a3c58fa04ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8cba3a3c58fa04ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8cba3a3c58fa04ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8cba3a3c58fa04ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8cba3a3c58fa04ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_8cba3a3c58fa04ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8cba3a3c58fa04ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_8cba3a3c58fa04ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8cba3a3c58fa04ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8cba3a3c58fa04ff)]
    fn native_8cba3a3c58fa04ff(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8cba3a3c58fa04ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cba3a3c58fa04ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CBA3A3C58FA04FF,
        GROUP_NAME,
        "count_rust_item_d_n_fn_8cba3a3c58fa04ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cba3a3c58fa04ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cba3a3c58fa04ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cba3a3c58fa04ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cba3a3c58fa04ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cba3a3c58fa04ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cba3a3c58fa04ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cba3a3c58fa04ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cba3a3c58fa04ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cba3a3c58fa04ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cba3a3c58fa04ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cba3a3c58fa04ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cba3a3c58fa04ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cba3a3c58fa04ff)]
    fn rust_8cba3a3c58fa04ff(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cba3a3c58fa04ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cba3a3c58fa04ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CBA3A3C58FA04FF,
        GROUP_NAME,
        "count_rust_item_d_n_fn_8cba3a3c58fa04ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cba3a3c58fa04ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cba3a3c58fa04ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cba3a3c58fa04ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cba3a3c58fa04ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cba3a3c58fa04ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cba3a3c58fa04ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cba3a3c58fa04ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cba3a3c58fa04ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cba3a3c58fa04ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cba3a3c58fa04ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cba3a3c58fa04ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cba3a3c58fa04ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cba3a3c58fa04ff)]
    fn reference_8cba3a3c58fa04ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cba3a3c58fa04ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_afa728ed715e1908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFA728ED715E1908,
        GROUP_NAME,
        "count_pcre_https_drive_google_com_afa728ed715e1908"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_afa728ed715e1908)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_afa728ed715e1908)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_afa728ed715e1908)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_afa728ed715e1908)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_afa728ed715e1908)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_afa728ed715e1908)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_afa728ed715e1908)]
    #[bench::zero_run(args = (7usize), setup = setup_native_afa728ed715e1908)]
    #[bench::space_run(args = (8usize), setup = setup_native_afa728ed715e1908)]
    #[bench::newline_run(args = (9usize), setup = setup_native_afa728ed715e1908)]
    #[bench::alternating(args = (10usize), setup = setup_native_afa728ed715e1908)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_afa728ed715e1908)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_afa728ed715e1908)]
    fn native_afa728ed715e1908(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_afa728ed715e1908"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afa728ed715e1908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFA728ED715E1908,
        GROUP_NAME,
        "count_rust_https_drive_google_com_afa728ed715e1908"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afa728ed715e1908)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afa728ed715e1908)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afa728ed715e1908)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afa728ed715e1908)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afa728ed715e1908)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afa728ed715e1908)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afa728ed715e1908)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afa728ed715e1908)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afa728ed715e1908)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afa728ed715e1908)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afa728ed715e1908)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afa728ed715e1908)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afa728ed715e1908)]
    fn rust_afa728ed715e1908(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afa728ed715e1908"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afa728ed715e1908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFA728ED715E1908,
        GROUP_NAME,
        "count_rust_https_drive_google_com_afa728ed715e1908"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afa728ed715e1908)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afa728ed715e1908)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afa728ed715e1908)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afa728ed715e1908)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afa728ed715e1908)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afa728ed715e1908)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afa728ed715e1908)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afa728ed715e1908)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afa728ed715e1908)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afa728ed715e1908)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afa728ed715e1908)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afa728ed715e1908)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afa728ed715e1908)]
    fn reference_afa728ed715e1908(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afa728ed715e1908"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_941e555f3af17836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_941E555F3AF17836, GROUP_NAME, "count_rust_https_941e555f3af17836")]
    #[bench::empty(args = (0usize), setup = setup_rust_941e555f3af17836)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_941e555f3af17836)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_941e555f3af17836)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_941e555f3af17836)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_941e555f3af17836)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_941e555f3af17836)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_941e555f3af17836)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_941e555f3af17836)]
    #[bench::space_run(args = (8usize), setup = setup_rust_941e555f3af17836)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_941e555f3af17836)]
    #[bench::alternating(args = (10usize), setup = setup_rust_941e555f3af17836)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_941e555f3af17836)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_941e555f3af17836)]
    fn rust_941e555f3af17836(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_941e555f3af17836"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_941e555f3af17836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_941E555F3AF17836,
        GROUP_NAME,
        "count_rust_https_941e555f3af17836"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_941e555f3af17836)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_941e555f3af17836)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_941e555f3af17836)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_941e555f3af17836)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_941e555f3af17836)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_941e555f3af17836)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_941e555f3af17836)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_941e555f3af17836)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_941e555f3af17836)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_941e555f3af17836)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_941e555f3af17836)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_941e555f3af17836)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_941e555f3af17836)]
    fn reference_941e555f3af17836(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_941e555f3af17836"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eaa59cc62d60b3ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EAA59CC62D60B3ED,
        GROUP_NAME,
        "count_pcre_https_png_jpg_jpeg_eaa59cc62d60b3ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eaa59cc62d60b3ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eaa59cc62d60b3ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eaa59cc62d60b3ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eaa59cc62d60b3ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eaa59cc62d60b3ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eaa59cc62d60b3ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eaa59cc62d60b3ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eaa59cc62d60b3ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_eaa59cc62d60b3ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eaa59cc62d60b3ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_eaa59cc62d60b3ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eaa59cc62d60b3ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eaa59cc62d60b3ed)]
    fn native_eaa59cc62d60b3ed(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eaa59cc62d60b3ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eaa59cc62d60b3ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAA59CC62D60B3ED,
        GROUP_NAME,
        "count_rust_https_png_jpg_jpeg_eaa59cc62d60b3ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eaa59cc62d60b3ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eaa59cc62d60b3ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eaa59cc62d60b3ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eaa59cc62d60b3ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eaa59cc62d60b3ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eaa59cc62d60b3ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eaa59cc62d60b3ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eaa59cc62d60b3ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eaa59cc62d60b3ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eaa59cc62d60b3ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eaa59cc62d60b3ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eaa59cc62d60b3ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eaa59cc62d60b3ed)]
    fn rust_eaa59cc62d60b3ed(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eaa59cc62d60b3ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eaa59cc62d60b3ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAA59CC62D60B3ED,
        GROUP_NAME,
        "count_rust_https_png_jpg_jpeg_eaa59cc62d60b3ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eaa59cc62d60b3ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eaa59cc62d60b3ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eaa59cc62d60b3ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eaa59cc62d60b3ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eaa59cc62d60b3ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eaa59cc62d60b3ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eaa59cc62d60b3ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eaa59cc62d60b3ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eaa59cc62d60b3ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eaa59cc62d60b3ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eaa59cc62d60b3ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eaa59cc62d60b3ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eaa59cc62d60b3ed)]
    fn reference_eaa59cc62d60b3ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eaa59cc62d60b3ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d8be615011f2ca7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D8BE615011F2CA7,
        GROUP_NAME,
        "count_pcre_https_mov_mp4_webm_1d8be615011f2ca7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d8be615011f2ca7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d8be615011f2ca7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d8be615011f2ca7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d8be615011f2ca7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d8be615011f2ca7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d8be615011f2ca7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d8be615011f2ca7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d8be615011f2ca7)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d8be615011f2ca7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d8be615011f2ca7)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d8be615011f2ca7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d8be615011f2ca7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d8be615011f2ca7)]
    fn native_1d8be615011f2ca7(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d8be615011f2ca7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d8be615011f2ca7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D8BE615011F2CA7,
        GROUP_NAME,
        "count_rust_https_mov_mp4_webm_1d8be615011f2ca7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d8be615011f2ca7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d8be615011f2ca7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d8be615011f2ca7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d8be615011f2ca7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d8be615011f2ca7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d8be615011f2ca7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d8be615011f2ca7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d8be615011f2ca7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d8be615011f2ca7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d8be615011f2ca7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d8be615011f2ca7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d8be615011f2ca7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d8be615011f2ca7)]
    fn rust_1d8be615011f2ca7(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d8be615011f2ca7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d8be615011f2ca7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D8BE615011F2CA7,
        GROUP_NAME,
        "count_rust_https_mov_mp4_webm_1d8be615011f2ca7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d8be615011f2ca7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d8be615011f2ca7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d8be615011f2ca7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d8be615011f2ca7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d8be615011f2ca7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d8be615011f2ca7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d8be615011f2ca7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d8be615011f2ca7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d8be615011f2ca7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d8be615011f2ca7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d8be615011f2ca7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d8be615011f2ca7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d8be615011f2ca7)]
    fn reference_1d8be615011f2ca7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d8be615011f2ca7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a69dbf0518dc07b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A69DBF0518DC07B,
        GROUP_NAME,
        "count_pcre_https_mp3_ogg_opus_0a69dbf0518dc07b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a69dbf0518dc07b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a69dbf0518dc07b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a69dbf0518dc07b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a69dbf0518dc07b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a69dbf0518dc07b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a69dbf0518dc07b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a69dbf0518dc07b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a69dbf0518dc07b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a69dbf0518dc07b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a69dbf0518dc07b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a69dbf0518dc07b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a69dbf0518dc07b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a69dbf0518dc07b)]
    fn native_0a69dbf0518dc07b(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a69dbf0518dc07b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a69dbf0518dc07b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A69DBF0518DC07B,
        GROUP_NAME,
        "count_rust_https_mp3_ogg_opus_0a69dbf0518dc07b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a69dbf0518dc07b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a69dbf0518dc07b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a69dbf0518dc07b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a69dbf0518dc07b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a69dbf0518dc07b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a69dbf0518dc07b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a69dbf0518dc07b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a69dbf0518dc07b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a69dbf0518dc07b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a69dbf0518dc07b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a69dbf0518dc07b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a69dbf0518dc07b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a69dbf0518dc07b)]
    fn rust_0a69dbf0518dc07b(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a69dbf0518dc07b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a69dbf0518dc07b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A69DBF0518DC07B,
        GROUP_NAME,
        "count_rust_https_mp3_ogg_opus_0a69dbf0518dc07b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a69dbf0518dc07b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a69dbf0518dc07b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a69dbf0518dc07b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a69dbf0518dc07b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a69dbf0518dc07b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a69dbf0518dc07b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a69dbf0518dc07b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a69dbf0518dc07b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a69dbf0518dc07b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a69dbf0518dc07b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a69dbf0518dc07b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a69dbf0518dc07b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a69dbf0518dc07b)]
    fn reference_0a69dbf0518dc07b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a69dbf0518dc07b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_453ec15de214be7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_453EC15DE214BE7E,
        GROUP_NAME,
        "count_pcre_https_pdf_453ec15de214be7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_453ec15de214be7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_453ec15de214be7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_453ec15de214be7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_453ec15de214be7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_453ec15de214be7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_453ec15de214be7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_453ec15de214be7e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_453ec15de214be7e)]
    #[bench::space_run(args = (8usize), setup = setup_native_453ec15de214be7e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_453ec15de214be7e)]
    #[bench::alternating(args = (10usize), setup = setup_native_453ec15de214be7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_453ec15de214be7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_453ec15de214be7e)]
    fn native_453ec15de214be7e(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_453ec15de214be7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_453ec15de214be7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_453EC15DE214BE7E,
        GROUP_NAME,
        "count_rust_https_pdf_453ec15de214be7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_453ec15de214be7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_453ec15de214be7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_453ec15de214be7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_453ec15de214be7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_453ec15de214be7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_453ec15de214be7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_453ec15de214be7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_453ec15de214be7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_453ec15de214be7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_453ec15de214be7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_453ec15de214be7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_453ec15de214be7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_453ec15de214be7e)]
    fn rust_453ec15de214be7e(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_453ec15de214be7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_453ec15de214be7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_453EC15DE214BE7E,
        GROUP_NAME,
        "count_rust_https_pdf_453ec15de214be7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_453ec15de214be7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_453ec15de214be7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_453ec15de214be7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_453ec15de214be7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_453ec15de214be7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_453ec15de214be7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_453ec15de214be7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_453ec15de214be7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_453ec15de214be7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_453ec15de214be7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_453ec15de214be7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_453ec15de214be7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_453ec15de214be7e)]
    fn reference_453ec15de214be7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_453ec15de214be7e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84357a4bf6e8b5cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84357A4BF6E8B5CC,
        GROUP_NAME,
        "count_pcre_a_z_w_84357a4bf6e8b5cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84357a4bf6e8b5cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84357a4bf6e8b5cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84357a4bf6e8b5cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84357a4bf6e8b5cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84357a4bf6e8b5cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84357a4bf6e8b5cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84357a4bf6e8b5cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84357a4bf6e8b5cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_84357a4bf6e8b5cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84357a4bf6e8b5cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_84357a4bf6e8b5cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84357a4bf6e8b5cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84357a4bf6e8b5cc)]
    fn native_84357a4bf6e8b5cc(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84357a4bf6e8b5cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84357a4bf6e8b5cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_84357A4BF6E8B5CC, GROUP_NAME, "count_rust_a_z_w_84357a4bf6e8b5cc")]
    #[bench::empty(args = (0usize), setup = setup_rust_84357a4bf6e8b5cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84357a4bf6e8b5cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84357a4bf6e8b5cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84357a4bf6e8b5cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84357a4bf6e8b5cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84357a4bf6e8b5cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84357a4bf6e8b5cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84357a4bf6e8b5cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84357a4bf6e8b5cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84357a4bf6e8b5cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84357a4bf6e8b5cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84357a4bf6e8b5cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84357a4bf6e8b5cc)]
    fn rust_84357a4bf6e8b5cc(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84357a4bf6e8b5cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84357a4bf6e8b5cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84357A4BF6E8B5CC,
        GROUP_NAME,
        "count_rust_a_z_w_84357a4bf6e8b5cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84357a4bf6e8b5cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84357a4bf6e8b5cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84357a4bf6e8b5cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84357a4bf6e8b5cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84357a4bf6e8b5cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84357a4bf6e8b5cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84357a4bf6e8b5cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84357a4bf6e8b5cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84357a4bf6e8b5cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84357a4bf6e8b5cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84357a4bf6e8b5cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84357a4bf6e8b5cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84357a4bf6e8b5cc)]
    fn reference_84357a4bf6e8b5cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84357a4bf6e8b5cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e8e019e2d8a8223b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E8E019E2D8A8223B,
        GROUP_NAME,
        "count_pcre_pattern_e8e019e2d8a8223b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e8e019e2d8a8223b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e8e019e2d8a8223b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e8e019e2d8a8223b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e8e019e2d8a8223b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e8e019e2d8a8223b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e8e019e2d8a8223b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e8e019e2d8a8223b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e8e019e2d8a8223b)]
    #[bench::space_run(args = (8usize), setup = setup_native_e8e019e2d8a8223b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e8e019e2d8a8223b)]
    #[bench::alternating(args = (10usize), setup = setup_native_e8e019e2d8a8223b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e8e019e2d8a8223b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e8e019e2d8a8223b)]
    fn native_e8e019e2d8a8223b(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e8e019e2d8a8223b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8e019e2d8a8223b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8E019E2D8A8223B,
        GROUP_NAME,
        "count_rust_pattern_e8e019e2d8a8223b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8e019e2d8a8223b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8e019e2d8a8223b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8e019e2d8a8223b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8e019e2d8a8223b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8e019e2d8a8223b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8e019e2d8a8223b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8e019e2d8a8223b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8e019e2d8a8223b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8e019e2d8a8223b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8e019e2d8a8223b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8e019e2d8a8223b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8e019e2d8a8223b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8e019e2d8a8223b)]
    fn rust_e8e019e2d8a8223b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8e019e2d8a8223b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8e019e2d8a8223b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8E019E2D8A8223B,
        GROUP_NAME,
        "count_rust_pattern_e8e019e2d8a8223b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8e019e2d8a8223b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8e019e2d8a8223b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8e019e2d8a8223b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8e019e2d8a8223b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8e019e2d8a8223b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8e019e2d8a8223b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8e019e2d8a8223b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8e019e2d8a8223b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8e019e2d8a8223b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8e019e2d8a8223b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8e019e2d8a8223b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8e019e2d8a8223b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8e019e2d8a8223b)]
    fn reference_e8e019e2d8a8223b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8e019e2d8a8223b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ce4d2f74e01c4a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5CE4D2F74E01C4A0,
        GROUP_NAME,
        "count_pcre_pattern_5ce4d2f74e01c4a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ce4d2f74e01c4a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ce4d2f74e01c4a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ce4d2f74e01c4a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ce4d2f74e01c4a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ce4d2f74e01c4a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ce4d2f74e01c4a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ce4d2f74e01c4a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ce4d2f74e01c4a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ce4d2f74e01c4a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ce4d2f74e01c4a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ce4d2f74e01c4a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ce4d2f74e01c4a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ce4d2f74e01c4a0)]
    fn native_5ce4d2f74e01c4a0(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ce4d2f74e01c4a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ce4d2f74e01c4a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CE4D2F74E01C4A0,
        GROUP_NAME,
        "count_rust_pattern_5ce4d2f74e01c4a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ce4d2f74e01c4a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ce4d2f74e01c4a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ce4d2f74e01c4a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ce4d2f74e01c4a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ce4d2f74e01c4a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ce4d2f74e01c4a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ce4d2f74e01c4a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ce4d2f74e01c4a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ce4d2f74e01c4a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ce4d2f74e01c4a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ce4d2f74e01c4a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ce4d2f74e01c4a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ce4d2f74e01c4a0)]
    fn rust_5ce4d2f74e01c4a0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ce4d2f74e01c4a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ce4d2f74e01c4a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CE4D2F74E01C4A0,
        GROUP_NAME,
        "count_rust_pattern_5ce4d2f74e01c4a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ce4d2f74e01c4a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ce4d2f74e01c4a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ce4d2f74e01c4a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ce4d2f74e01c4a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ce4d2f74e01c4a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ce4d2f74e01c4a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ce4d2f74e01c4a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ce4d2f74e01c4a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ce4d2f74e01c4a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ce4d2f74e01c4a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ce4d2f74e01c4a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ce4d2f74e01c4a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ce4d2f74e01c4a0)]
    fn reference_5ce4d2f74e01c4a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ce4d2f74e01c4a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b42e9bb060b863ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B42E9BB060B863AE,
        GROUP_NAME,
        "count_pcre_p_scheme_p_authority_b42e9bb060b863ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b42e9bb060b863ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b42e9bb060b863ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b42e9bb060b863ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b42e9bb060b863ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b42e9bb060b863ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b42e9bb060b863ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b42e9bb060b863ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b42e9bb060b863ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_b42e9bb060b863ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b42e9bb060b863ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_b42e9bb060b863ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b42e9bb060b863ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b42e9bb060b863ae)]
    fn native_b42e9bb060b863ae(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b42e9bb060b863ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b42e9bb060b863ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B42E9BB060B863AE,
        GROUP_NAME,
        "count_rust_p_scheme_p_authority_b42e9bb060b863ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b42e9bb060b863ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b42e9bb060b863ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b42e9bb060b863ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b42e9bb060b863ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b42e9bb060b863ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b42e9bb060b863ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b42e9bb060b863ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b42e9bb060b863ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b42e9bb060b863ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b42e9bb060b863ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b42e9bb060b863ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b42e9bb060b863ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b42e9bb060b863ae)]
    fn rust_b42e9bb060b863ae(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b42e9bb060b863ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b42e9bb060b863ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B42E9BB060B863AE,
        GROUP_NAME,
        "count_rust_p_scheme_p_authority_b42e9bb060b863ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b42e9bb060b863ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b42e9bb060b863ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b42e9bb060b863ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b42e9bb060b863ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b42e9bb060b863ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b42e9bb060b863ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b42e9bb060b863ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b42e9bb060b863ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b42e9bb060b863ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b42e9bb060b863ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b42e9bb060b863ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b42e9bb060b863ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b42e9bb060b863ae)]
    fn reference_b42e9bb060b863ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b42e9bb060b863ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad6ddd9ece0721d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD6DDD9ECE0721D9,
        GROUP_NAME,
        "count_pcre_pattern_ad6ddd9ece0721d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad6ddd9ece0721d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad6ddd9ece0721d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad6ddd9ece0721d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad6ddd9ece0721d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad6ddd9ece0721d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad6ddd9ece0721d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad6ddd9ece0721d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad6ddd9ece0721d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad6ddd9ece0721d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad6ddd9ece0721d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad6ddd9ece0721d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad6ddd9ece0721d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad6ddd9ece0721d9)]
    fn native_ad6ddd9ece0721d9(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad6ddd9ece0721d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad6ddd9ece0721d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD6DDD9ECE0721D9,
        GROUP_NAME,
        "count_rust_pattern_ad6ddd9ece0721d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad6ddd9ece0721d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad6ddd9ece0721d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad6ddd9ece0721d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad6ddd9ece0721d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad6ddd9ece0721d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad6ddd9ece0721d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad6ddd9ece0721d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad6ddd9ece0721d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad6ddd9ece0721d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad6ddd9ece0721d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad6ddd9ece0721d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad6ddd9ece0721d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad6ddd9ece0721d9)]
    fn rust_ad6ddd9ece0721d9(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad6ddd9ece0721d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad6ddd9ece0721d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD6DDD9ECE0721D9,
        GROUP_NAME,
        "count_rust_pattern_ad6ddd9ece0721d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad6ddd9ece0721d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad6ddd9ece0721d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad6ddd9ece0721d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad6ddd9ece0721d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad6ddd9ece0721d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad6ddd9ece0721d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad6ddd9ece0721d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad6ddd9ece0721d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad6ddd9ece0721d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad6ddd9ece0721d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad6ddd9ece0721d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad6ddd9ece0721d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad6ddd9ece0721d9)]
    fn reference_ad6ddd9ece0721d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad6ddd9ece0721d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b39461fa152d0f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B39461FA152D0F8,
        GROUP_NAME,
        "count_pcre_ssl_tls_d_4b39461fa152d0f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b39461fa152d0f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b39461fa152d0f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b39461fa152d0f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b39461fa152d0f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b39461fa152d0f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b39461fa152d0f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b39461fa152d0f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b39461fa152d0f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b39461fa152d0f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b39461fa152d0f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b39461fa152d0f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b39461fa152d0f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b39461fa152d0f8)]
    fn native_4b39461fa152d0f8(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b39461fa152d0f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b39461fa152d0f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B39461FA152D0F8,
        GROUP_NAME,
        "count_rust_ssl_tls_d_4b39461fa152d0f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b39461fa152d0f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b39461fa152d0f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b39461fa152d0f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b39461fa152d0f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b39461fa152d0f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b39461fa152d0f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b39461fa152d0f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b39461fa152d0f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b39461fa152d0f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b39461fa152d0f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b39461fa152d0f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b39461fa152d0f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b39461fa152d0f8)]
    fn rust_4b39461fa152d0f8(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b39461fa152d0f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b39461fa152d0f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B39461FA152D0F8,
        GROUP_NAME,
        "count_rust_ssl_tls_d_4b39461fa152d0f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b39461fa152d0f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b39461fa152d0f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b39461fa152d0f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b39461fa152d0f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b39461fa152d0f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b39461fa152d0f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b39461fa152d0f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b39461fa152d0f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b39461fa152d0f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b39461fa152d0f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b39461fa152d0f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b39461fa152d0f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b39461fa152d0f8)]
    fn reference_4b39461fa152d0f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b39461fa152d0f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c2d873bb4976c698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C2D873BB4976C698,
        GROUP_NAME,
        "count_pcre_w_2_on_a_c2d873bb4976c698"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c2d873bb4976c698)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c2d873bb4976c698)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c2d873bb4976c698)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c2d873bb4976c698)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c2d873bb4976c698)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c2d873bb4976c698)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c2d873bb4976c698)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c2d873bb4976c698)]
    #[bench::space_run(args = (8usize), setup = setup_native_c2d873bb4976c698)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c2d873bb4976c698)]
    #[bench::alternating(args = (10usize), setup = setup_native_c2d873bb4976c698)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c2d873bb4976c698)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c2d873bb4976c698)]
    fn native_c2d873bb4976c698(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c2d873bb4976c698"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2d873bb4976c698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2D873BB4976C698,
        GROUP_NAME,
        "count_rust_w_2_on_a_c2d873bb4976c698"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2d873bb4976c698)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2d873bb4976c698)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2d873bb4976c698)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2d873bb4976c698)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2d873bb4976c698)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2d873bb4976c698)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2d873bb4976c698)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2d873bb4976c698)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2d873bb4976c698)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2d873bb4976c698)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2d873bb4976c698)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2d873bb4976c698)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2d873bb4976c698)]
    fn rust_c2d873bb4976c698(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2d873bb4976c698"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2d873bb4976c698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2D873BB4976C698,
        GROUP_NAME,
        "count_rust_w_2_on_a_c2d873bb4976c698"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2d873bb4976c698)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2d873bb4976c698)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2d873bb4976c698)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2d873bb4976c698)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2d873bb4976c698)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2d873bb4976c698)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2d873bb4976c698)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2d873bb4976c698)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2d873bb4976c698)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2d873bb4976c698)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2d873bb4976c698)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2d873bb4976c698)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2d873bb4976c698)]
    fn reference_c2d873bb4976c698(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2d873bb4976c698"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32996c8bbc80f47f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32996C8BBC80F47F,
        GROUP_NAME,
        "count_pcre_2_4_2_3_32996c8bbc80f47f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32996c8bbc80f47f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32996c8bbc80f47f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32996c8bbc80f47f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32996c8bbc80f47f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32996c8bbc80f47f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32996c8bbc80f47f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32996c8bbc80f47f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32996c8bbc80f47f)]
    #[bench::space_run(args = (8usize), setup = setup_native_32996c8bbc80f47f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32996c8bbc80f47f)]
    #[bench::alternating(args = (10usize), setup = setup_native_32996c8bbc80f47f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32996c8bbc80f47f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32996c8bbc80f47f)]
    fn native_32996c8bbc80f47f(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32996c8bbc80f47f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32996c8bbc80f47f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32996C8BBC80F47F,
        GROUP_NAME,
        "count_rust_2_4_2_3_32996c8bbc80f47f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32996c8bbc80f47f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32996c8bbc80f47f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32996c8bbc80f47f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32996c8bbc80f47f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32996c8bbc80f47f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32996c8bbc80f47f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32996c8bbc80f47f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32996c8bbc80f47f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32996c8bbc80f47f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32996c8bbc80f47f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32996c8bbc80f47f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32996c8bbc80f47f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32996c8bbc80f47f)]
    fn rust_32996c8bbc80f47f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32996c8bbc80f47f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32996c8bbc80f47f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32996C8BBC80F47F,
        GROUP_NAME,
        "count_rust_2_4_2_3_32996c8bbc80f47f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32996c8bbc80f47f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32996c8bbc80f47f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32996c8bbc80f47f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32996c8bbc80f47f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32996c8bbc80f47f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32996c8bbc80f47f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32996c8bbc80f47f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32996c8bbc80f47f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32996c8bbc80f47f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32996c8bbc80f47f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32996c8bbc80f47f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32996c8bbc80f47f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32996c8bbc80f47f)]
    fn reference_32996c8bbc80f47f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32996c8bbc80f47f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a56eafe0696760a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A56EAFE0696760A2,
        GROUP_NAME,
        "count_rust_https_www_google_w_a56eafe0696760a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a56eafe0696760a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a56eafe0696760a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a56eafe0696760a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a56eafe0696760a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a56eafe0696760a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a56eafe0696760a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a56eafe0696760a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a56eafe0696760a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a56eafe0696760a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a56eafe0696760a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a56eafe0696760a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a56eafe0696760a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a56eafe0696760a2)]
    fn rust_a56eafe0696760a2(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a56eafe0696760a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a56eafe0696760a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A56EAFE0696760A2,
        GROUP_NAME,
        "count_rust_https_www_google_w_a56eafe0696760a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a56eafe0696760a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a56eafe0696760a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a56eafe0696760a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a56eafe0696760a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a56eafe0696760a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a56eafe0696760a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a56eafe0696760a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a56eafe0696760a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a56eafe0696760a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a56eafe0696760a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a56eafe0696760a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a56eafe0696760a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a56eafe0696760a2)]
    fn reference_a56eafe0696760a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a56eafe0696760a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aca9ec3b316a313b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACA9EC3B316A313B,
        GROUP_NAME,
        "count_rust_https_maps_google_w_aca9ec3b316a313b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aca9ec3b316a313b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aca9ec3b316a313b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aca9ec3b316a313b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aca9ec3b316a313b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aca9ec3b316a313b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aca9ec3b316a313b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aca9ec3b316a313b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aca9ec3b316a313b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aca9ec3b316a313b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aca9ec3b316a313b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aca9ec3b316a313b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aca9ec3b316a313b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aca9ec3b316a313b)]
    fn rust_aca9ec3b316a313b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aca9ec3b316a313b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aca9ec3b316a313b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACA9EC3B316A313B,
        GROUP_NAME,
        "count_rust_https_maps_google_w_aca9ec3b316a313b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aca9ec3b316a313b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aca9ec3b316a313b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aca9ec3b316a313b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aca9ec3b316a313b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aca9ec3b316a313b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aca9ec3b316a313b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aca9ec3b316a313b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aca9ec3b316a313b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aca9ec3b316a313b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aca9ec3b316a313b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aca9ec3b316a313b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aca9ec3b316a313b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aca9ec3b316a313b)]
    fn reference_aca9ec3b316a313b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aca9ec3b316a313b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e26e387a5e5994c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E26E387A5E5994C6,
        GROUP_NAME,
        "count_rust_https_www_google_w_e26e387a5e5994c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e26e387a5e5994c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e26e387a5e5994c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e26e387a5e5994c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e26e387a5e5994c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e26e387a5e5994c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e26e387a5e5994c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e26e387a5e5994c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e26e387a5e5994c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e26e387a5e5994c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e26e387a5e5994c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e26e387a5e5994c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e26e387a5e5994c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e26e387a5e5994c6)]
    fn rust_e26e387a5e5994c6(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e26e387a5e5994c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e26e387a5e5994c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E26E387A5E5994C6,
        GROUP_NAME,
        "count_rust_https_www_google_w_e26e387a5e5994c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e26e387a5e5994c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e26e387a5e5994c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e26e387a5e5994c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e26e387a5e5994c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e26e387a5e5994c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e26e387a5e5994c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e26e387a5e5994c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e26e387a5e5994c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e26e387a5e5994c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e26e387a5e5994c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e26e387a5e5994c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e26e387a5e5994c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e26e387a5e5994c6)]
    fn reference_e26e387a5e5994c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e26e387a5e5994c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c32d35cd3717dd8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C32D35CD3717DD8A,
        GROUP_NAME,
        "count_pcre_https_www_google_w_c32d35cd3717dd8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c32d35cd3717dd8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c32d35cd3717dd8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c32d35cd3717dd8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c32d35cd3717dd8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c32d35cd3717dd8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c32d35cd3717dd8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c32d35cd3717dd8a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c32d35cd3717dd8a)]
    #[bench::space_run(args = (8usize), setup = setup_native_c32d35cd3717dd8a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c32d35cd3717dd8a)]
    #[bench::alternating(args = (10usize), setup = setup_native_c32d35cd3717dd8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c32d35cd3717dd8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c32d35cd3717dd8a)]
    fn native_c32d35cd3717dd8a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c32d35cd3717dd8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c32d35cd3717dd8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C32D35CD3717DD8A,
        GROUP_NAME,
        "count_rust_https_www_google_w_c32d35cd3717dd8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c32d35cd3717dd8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c32d35cd3717dd8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c32d35cd3717dd8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c32d35cd3717dd8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c32d35cd3717dd8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c32d35cd3717dd8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c32d35cd3717dd8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c32d35cd3717dd8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c32d35cd3717dd8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c32d35cd3717dd8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c32d35cd3717dd8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c32d35cd3717dd8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c32d35cd3717dd8a)]
    fn rust_c32d35cd3717dd8a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c32d35cd3717dd8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c32d35cd3717dd8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C32D35CD3717DD8A,
        GROUP_NAME,
        "count_rust_https_www_google_w_c32d35cd3717dd8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c32d35cd3717dd8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c32d35cd3717dd8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c32d35cd3717dd8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c32d35cd3717dd8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c32d35cd3717dd8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c32d35cd3717dd8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c32d35cd3717dd8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c32d35cd3717dd8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c32d35cd3717dd8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c32d35cd3717dd8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c32d35cd3717dd8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c32d35cd3717dd8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c32d35cd3717dd8a)]
    fn reference_c32d35cd3717dd8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c32d35cd3717dd8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_996f8b0dd5f412b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_996F8B0DD5F412B3,
        GROUP_NAME,
        "count_rust_https_w_w_d_996f8b0dd5f412b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_996f8b0dd5f412b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_996f8b0dd5f412b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_996f8b0dd5f412b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_996f8b0dd5f412b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_996f8b0dd5f412b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_996f8b0dd5f412b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_996f8b0dd5f412b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_996f8b0dd5f412b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_996f8b0dd5f412b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_996f8b0dd5f412b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_996f8b0dd5f412b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_996f8b0dd5f412b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_996f8b0dd5f412b3)]
    fn rust_996f8b0dd5f412b3(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_996f8b0dd5f412b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_996f8b0dd5f412b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_996F8B0DD5F412B3,
        GROUP_NAME,
        "count_rust_https_w_w_d_996f8b0dd5f412b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_996f8b0dd5f412b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_996f8b0dd5f412b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_996f8b0dd5f412b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_996f8b0dd5f412b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_996f8b0dd5f412b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_996f8b0dd5f412b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_996f8b0dd5f412b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_996f8b0dd5f412b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_996f8b0dd5f412b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_996f8b0dd5f412b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_996f8b0dd5f412b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_996f8b0dd5f412b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_996f8b0dd5f412b3)]
    fn reference_996f8b0dd5f412b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_996f8b0dd5f412b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5314fda7bab291f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5314FDA7BAB291F,
        GROUP_NAME,
        "count_pcre_d_d_d_ee_c5314fda7bab291f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5314fda7bab291f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5314fda7bab291f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5314fda7bab291f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5314fda7bab291f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5314fda7bab291f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5314fda7bab291f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5314fda7bab291f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5314fda7bab291f)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5314fda7bab291f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5314fda7bab291f)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5314fda7bab291f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5314fda7bab291f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5314fda7bab291f)]
    fn native_c5314fda7bab291f(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5314fda7bab291f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5314fda7bab291f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5314FDA7BAB291F,
        GROUP_NAME,
        "count_rust_d_d_d_ee_c5314fda7bab291f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5314fda7bab291f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5314fda7bab291f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5314fda7bab291f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5314fda7bab291f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5314fda7bab291f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5314fda7bab291f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5314fda7bab291f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5314fda7bab291f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5314fda7bab291f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5314fda7bab291f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5314fda7bab291f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5314fda7bab291f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5314fda7bab291f)]
    fn rust_c5314fda7bab291f(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5314fda7bab291f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5314fda7bab291f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5314FDA7BAB291F,
        GROUP_NAME,
        "count_rust_d_d_d_ee_c5314fda7bab291f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5314fda7bab291f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5314fda7bab291f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5314fda7bab291f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5314fda7bab291f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5314fda7bab291f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5314fda7bab291f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5314fda7bab291f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5314fda7bab291f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5314fda7bab291f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5314fda7bab291f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5314fda7bab291f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5314fda7bab291f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5314fda7bab291f)]
    fn reference_c5314fda7bab291f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5314fda7bab291f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca1ec35337c966ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA1EC35337C966CE,
        GROUP_NAME,
        "count_pcre_v_d_d_ca1ec35337c966ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca1ec35337c966ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca1ec35337c966ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca1ec35337c966ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca1ec35337c966ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca1ec35337c966ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca1ec35337c966ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca1ec35337c966ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca1ec35337c966ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca1ec35337c966ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca1ec35337c966ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca1ec35337c966ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca1ec35337c966ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca1ec35337c966ce)]
    fn native_ca1ec35337c966ce(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca1ec35337c966ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca1ec35337c966ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CA1EC35337C966CE, GROUP_NAME, "count_rust_v_d_d_ca1ec35337c966ce")]
    #[bench::empty(args = (0usize), setup = setup_rust_ca1ec35337c966ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca1ec35337c966ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca1ec35337c966ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca1ec35337c966ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca1ec35337c966ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca1ec35337c966ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca1ec35337c966ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca1ec35337c966ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca1ec35337c966ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca1ec35337c966ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca1ec35337c966ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca1ec35337c966ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca1ec35337c966ce)]
    fn rust_ca1ec35337c966ce(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca1ec35337c966ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca1ec35337c966ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA1EC35337C966CE,
        GROUP_NAME,
        "count_rust_v_d_d_ca1ec35337c966ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca1ec35337c966ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca1ec35337c966ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca1ec35337c966ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca1ec35337c966ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca1ec35337c966ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca1ec35337c966ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca1ec35337c966ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca1ec35337c966ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca1ec35337c966ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca1ec35337c966ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca1ec35337c966ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca1ec35337c966ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca1ec35337c966ce)]
    fn reference_ca1ec35337c966ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca1ec35337c966ce"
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
                criterion::BenchmarkId::new(RUST_040C5286A7BA1095.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_040c5286a7ba1095(regime);
                    bencher.iter(|| rust_040c5286a7ba1095(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_040C5286A7BA1095.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_040c5286a7ba1095(regime);
                    bencher.iter(|| reference_040c5286a7ba1095(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8D78173A17CC4A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8d78173a17cc4a8(regime);
                    bencher.iter(|| native_f8d78173a17cc4a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8D78173A17CC4A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8d78173a17cc4a8(regime);
                    bencher.iter(|| rust_f8d78173a17cc4a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8D78173A17CC4A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8d78173a17cc4a8(regime);
                    bencher.iter(|| reference_f8d78173a17cc4a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11F634072439D575.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11f634072439d575(regime);
                    bencher.iter(|| native_11f634072439d575(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11F634072439D575.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11f634072439d575(regime);
                    bencher.iter(|| rust_11f634072439d575(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11F634072439D575.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11f634072439d575(regime);
                    bencher.iter(|| reference_11f634072439d575(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62BB6F8195E66700.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62bb6f8195e66700(regime);
                    bencher.iter(|| native_62bb6f8195e66700(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62BB6F8195E66700.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62bb6f8195e66700(regime);
                    bencher.iter(|| rust_62bb6f8195e66700(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62BB6F8195E66700.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62bb6f8195e66700(regime);
                    bencher.iter(|| reference_62bb6f8195e66700(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE05188E74C9C6DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce05188e74c9c6db(regime);
                    bencher.iter(|| native_ce05188e74c9c6db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE05188E74C9C6DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce05188e74c9c6db(regime);
                    bencher.iter(|| rust_ce05188e74c9c6db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE05188E74C9C6DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce05188e74c9c6db(regime);
                    bencher.iter(|| reference_ce05188e74c9c6db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9BB49BCE5CD3F51C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9bb49bce5cd3f51c(regime);
                    bencher.iter(|| native_9bb49bce5cd3f51c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9BB49BCE5CD3F51C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9bb49bce5cd3f51c(regime);
                    bencher.iter(|| rust_9bb49bce5cd3f51c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BB49BCE5CD3F51C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9bb49bce5cd3f51c(regime);
                    bencher.iter(|| reference_9bb49bce5cd3f51c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_476ED0900B53A302.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_476ed0900b53a302(regime);
                    bencher.iter(|| native_476ed0900b53a302(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_476ED0900B53A302.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_476ed0900b53a302(regime);
                    bencher.iter(|| rust_476ed0900b53a302(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_476ED0900B53A302.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_476ed0900b53a302(regime);
                    bencher.iter(|| reference_476ed0900b53a302(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBF747EE38AE584D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bbf747ee38ae584d(regime);
                    bencher.iter(|| native_bbf747ee38ae584d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBF747EE38AE584D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbf747ee38ae584d(regime);
                    bencher.iter(|| rust_bbf747ee38ae584d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBF747EE38AE584D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbf747ee38ae584d(regime);
                    bencher.iter(|| reference_bbf747ee38ae584d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C7D246D99622299.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c7d246d99622299(regime);
                    bencher.iter(|| native_0c7d246d99622299(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C7D246D99622299.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c7d246d99622299(regime);
                    bencher.iter(|| rust_0c7d246d99622299(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C7D246D99622299.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c7d246d99622299(regime);
                    bencher.iter(|| reference_0c7d246d99622299(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9E264B223EEC24A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9e264b223eec24a(regime);
                    bencher.iter(|| rust_f9e264b223eec24a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9E264B223EEC24A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9e264b223eec24a(regime);
                    bencher.iter(|| reference_f9e264b223eec24a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8CBA3A3C58FA04FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8cba3a3c58fa04ff(regime);
                    bencher.iter(|| native_8cba3a3c58fa04ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CBA3A3C58FA04FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cba3a3c58fa04ff(regime);
                    bencher.iter(|| rust_8cba3a3c58fa04ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CBA3A3C58FA04FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cba3a3c58fa04ff(regime);
                    bencher.iter(|| reference_8cba3a3c58fa04ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFA728ED715E1908.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_afa728ed715e1908(regime);
                    bencher.iter(|| native_afa728ed715e1908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFA728ED715E1908.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afa728ed715e1908(regime);
                    bencher.iter(|| rust_afa728ed715e1908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFA728ED715E1908.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afa728ed715e1908(regime);
                    bencher.iter(|| reference_afa728ed715e1908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_941E555F3AF17836.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_941e555f3af17836(regime);
                    bencher.iter(|| rust_941e555f3af17836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_941E555F3AF17836.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_941e555f3af17836(regime);
                    bencher.iter(|| reference_941e555f3af17836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EAA59CC62D60B3ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eaa59cc62d60b3ed(regime);
                    bencher.iter(|| native_eaa59cc62d60b3ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAA59CC62D60B3ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eaa59cc62d60b3ed(regime);
                    bencher.iter(|| rust_eaa59cc62d60b3ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAA59CC62D60B3ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eaa59cc62d60b3ed(regime);
                    bencher.iter(|| reference_eaa59cc62d60b3ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D8BE615011F2CA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d8be615011f2ca7(regime);
                    bencher.iter(|| native_1d8be615011f2ca7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D8BE615011F2CA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d8be615011f2ca7(regime);
                    bencher.iter(|| rust_1d8be615011f2ca7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D8BE615011F2CA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d8be615011f2ca7(regime);
                    bencher.iter(|| reference_1d8be615011f2ca7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A69DBF0518DC07B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a69dbf0518dc07b(regime);
                    bencher.iter(|| native_0a69dbf0518dc07b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A69DBF0518DC07B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a69dbf0518dc07b(regime);
                    bencher.iter(|| rust_0a69dbf0518dc07b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A69DBF0518DC07B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a69dbf0518dc07b(regime);
                    bencher.iter(|| reference_0a69dbf0518dc07b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_453EC15DE214BE7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_453ec15de214be7e(regime);
                    bencher.iter(|| native_453ec15de214be7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_453EC15DE214BE7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_453ec15de214be7e(regime);
                    bencher.iter(|| rust_453ec15de214be7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_453EC15DE214BE7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_453ec15de214be7e(regime);
                    bencher.iter(|| reference_453ec15de214be7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84357A4BF6E8B5CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84357a4bf6e8b5cc(regime);
                    bencher.iter(|| native_84357a4bf6e8b5cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84357A4BF6E8B5CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84357a4bf6e8b5cc(regime);
                    bencher.iter(|| rust_84357a4bf6e8b5cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84357A4BF6E8B5CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84357a4bf6e8b5cc(regime);
                    bencher.iter(|| reference_84357a4bf6e8b5cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E8E019E2D8A8223B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e8e019e2d8a8223b(regime);
                    bencher.iter(|| native_e8e019e2d8a8223b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8E019E2D8A8223B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8e019e2d8a8223b(regime);
                    bencher.iter(|| rust_e8e019e2d8a8223b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8E019E2D8A8223B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8e019e2d8a8223b(regime);
                    bencher.iter(|| reference_e8e019e2d8a8223b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5CE4D2F74E01C4A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ce4d2f74e01c4a0(regime);
                    bencher.iter(|| native_5ce4d2f74e01c4a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CE4D2F74E01C4A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ce4d2f74e01c4a0(regime);
                    bencher.iter(|| rust_5ce4d2f74e01c4a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CE4D2F74E01C4A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ce4d2f74e01c4a0(regime);
                    bencher.iter(|| reference_5ce4d2f74e01c4a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B42E9BB060B863AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b42e9bb060b863ae(regime);
                    bencher.iter(|| native_b42e9bb060b863ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B42E9BB060B863AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b42e9bb060b863ae(regime);
                    bencher.iter(|| rust_b42e9bb060b863ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B42E9BB060B863AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b42e9bb060b863ae(regime);
                    bencher.iter(|| reference_b42e9bb060b863ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD6DDD9ECE0721D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad6ddd9ece0721d9(regime);
                    bencher.iter(|| native_ad6ddd9ece0721d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD6DDD9ECE0721D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad6ddd9ece0721d9(regime);
                    bencher.iter(|| rust_ad6ddd9ece0721d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD6DDD9ECE0721D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad6ddd9ece0721d9(regime);
                    bencher.iter(|| reference_ad6ddd9ece0721d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B39461FA152D0F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b39461fa152d0f8(regime);
                    bencher.iter(|| native_4b39461fa152d0f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B39461FA152D0F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b39461fa152d0f8(regime);
                    bencher.iter(|| rust_4b39461fa152d0f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B39461FA152D0F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b39461fa152d0f8(regime);
                    bencher.iter(|| reference_4b39461fa152d0f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C2D873BB4976C698.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c2d873bb4976c698(regime);
                    bencher.iter(|| native_c2d873bb4976c698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2D873BB4976C698.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2d873bb4976c698(regime);
                    bencher.iter(|| rust_c2d873bb4976c698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2D873BB4976C698.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2d873bb4976c698(regime);
                    bencher.iter(|| reference_c2d873bb4976c698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32996C8BBC80F47F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32996c8bbc80f47f(regime);
                    bencher.iter(|| native_32996c8bbc80f47f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32996C8BBC80F47F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32996c8bbc80f47f(regime);
                    bencher.iter(|| rust_32996c8bbc80f47f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32996C8BBC80F47F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32996c8bbc80f47f(regime);
                    bencher.iter(|| reference_32996c8bbc80f47f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A56EAFE0696760A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a56eafe0696760a2(regime);
                    bencher.iter(|| rust_a56eafe0696760a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A56EAFE0696760A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a56eafe0696760a2(regime);
                    bencher.iter(|| reference_a56eafe0696760a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACA9EC3B316A313B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aca9ec3b316a313b(regime);
                    bencher.iter(|| rust_aca9ec3b316a313b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACA9EC3B316A313B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aca9ec3b316a313b(regime);
                    bencher.iter(|| reference_aca9ec3b316a313b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E26E387A5E5994C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e26e387a5e5994c6(regime);
                    bencher.iter(|| rust_e26e387a5e5994c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E26E387A5E5994C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e26e387a5e5994c6(regime);
                    bencher.iter(|| reference_e26e387a5e5994c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C32D35CD3717DD8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c32d35cd3717dd8a(regime);
                    bencher.iter(|| native_c32d35cd3717dd8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C32D35CD3717DD8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c32d35cd3717dd8a(regime);
                    bencher.iter(|| rust_c32d35cd3717dd8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C32D35CD3717DD8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c32d35cd3717dd8a(regime);
                    bencher.iter(|| reference_c32d35cd3717dd8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_996F8B0DD5F412B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_996f8b0dd5f412b3(regime);
                    bencher.iter(|| rust_996f8b0dd5f412b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_996F8B0DD5F412B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_996f8b0dd5f412b3(regime);
                    bencher.iter(|| reference_996f8b0dd5f412b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5314FDA7BAB291F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5314fda7bab291f(regime);
                    bencher.iter(|| native_c5314fda7bab291f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5314FDA7BAB291F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5314fda7bab291f(regime);
                    bencher.iter(|| rust_c5314fda7bab291f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5314FDA7BAB291F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5314fda7bab291f(regime);
                    bencher.iter(|| reference_c5314fda7bab291f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA1EC35337C966CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca1ec35337c966ce(regime);
                    bencher.iter(|| native_ca1ec35337c966ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA1EC35337C966CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca1ec35337c966ce(regime);
                    bencher.iter(|| rust_ca1ec35337c966ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA1EC35337C966CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca1ec35337c966ce(regime);
                    bencher.iter(|| reference_ca1ec35337c966ce(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_040C5286A7BA1095 , REFERENCE_040C5286A7BA1095 , NATIVE_F8D78173A17CC4A8 , RUST_F8D78173A17CC4A8 , REFERENCE_F8D78173A17CC4A8 , NATIVE_11F634072439D575 , RUST_11F634072439D575 , REFERENCE_11F634072439D575 , NATIVE_62BB6F8195E66700 , RUST_62BB6F8195E66700 , REFERENCE_62BB6F8195E66700 , NATIVE_CE05188E74C9C6DB , RUST_CE05188E74C9C6DB , REFERENCE_CE05188E74C9C6DB , NATIVE_9BB49BCE5CD3F51C , RUST_9BB49BCE5CD3F51C , REFERENCE_9BB49BCE5CD3F51C , NATIVE_476ED0900B53A302 , RUST_476ED0900B53A302 , REFERENCE_476ED0900B53A302 , NATIVE_BBF747EE38AE584D , RUST_BBF747EE38AE584D , REFERENCE_BBF747EE38AE584D , NATIVE_0C7D246D99622299 , RUST_0C7D246D99622299 , REFERENCE_0C7D246D99622299 , RUST_F9E264B223EEC24A , REFERENCE_F9E264B223EEC24A , NATIVE_8CBA3A3C58FA04FF , RUST_8CBA3A3C58FA04FF , REFERENCE_8CBA3A3C58FA04FF , NATIVE_AFA728ED715E1908 , RUST_AFA728ED715E1908 , REFERENCE_AFA728ED715E1908 , RUST_941E555F3AF17836 , REFERENCE_941E555F3AF17836 , NATIVE_EAA59CC62D60B3ED , RUST_EAA59CC62D60B3ED , REFERENCE_EAA59CC62D60B3ED , NATIVE_1D8BE615011F2CA7 , RUST_1D8BE615011F2CA7 , REFERENCE_1D8BE615011F2CA7 , NATIVE_0A69DBF0518DC07B , RUST_0A69DBF0518DC07B , REFERENCE_0A69DBF0518DC07B , NATIVE_453EC15DE214BE7E , RUST_453EC15DE214BE7E , REFERENCE_453EC15DE214BE7E , NATIVE_84357A4BF6E8B5CC , RUST_84357A4BF6E8B5CC , REFERENCE_84357A4BF6E8B5CC , NATIVE_E8E019E2D8A8223B , RUST_E8E019E2D8A8223B , REFERENCE_E8E019E2D8A8223B , NATIVE_5CE4D2F74E01C4A0 , RUST_5CE4D2F74E01C4A0 , REFERENCE_5CE4D2F74E01C4A0 , NATIVE_B42E9BB060B863AE , RUST_B42E9BB060B863AE , REFERENCE_B42E9BB060B863AE , NATIVE_AD6DDD9ECE0721D9 , RUST_AD6DDD9ECE0721D9 , REFERENCE_AD6DDD9ECE0721D9 , NATIVE_4B39461FA152D0F8 , RUST_4B39461FA152D0F8 , REFERENCE_4B39461FA152D0F8 , NATIVE_C2D873BB4976C698 , RUST_C2D873BB4976C698 , REFERENCE_C2D873BB4976C698 , NATIVE_32996C8BBC80F47F , RUST_32996C8BBC80F47F , REFERENCE_32996C8BBC80F47F , RUST_A56EAFE0696760A2 , REFERENCE_A56EAFE0696760A2 , RUST_ACA9EC3B316A313B , REFERENCE_ACA9EC3B316A313B , RUST_E26E387A5E5994C6 , REFERENCE_E26E387A5E5994C6 , NATIVE_C32D35CD3717DD8A , RUST_C32D35CD3717DD8A , REFERENCE_C32D35CD3717DD8A , RUST_996F8B0DD5F412B3 , REFERENCE_996F8B0DD5F412B3 , NATIVE_C5314FDA7BAB291F , RUST_C5314FDA7BAB291F , REFERENCE_C5314FDA7BAB291F , NATIVE_CA1EC35337C966CE , RUST_CA1EC35337C966CE , REFERENCE_CA1EC35337C966CE] , } , } ,);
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
