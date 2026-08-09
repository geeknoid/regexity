//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_unicode_anchored_003";
regexity::regex!(Native0, "^[^\\s]+(?:(?: [^\\s]+){1,2})?$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[^\\s]+(?:(?: [^\\s]+){1,2})?$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^\\s+/([^=]+)=?(.+)?", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^\\s+/([^=]+)=?(.+)?", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\w{2,}:\\/\\/(\\S+\\/?)+$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\w{2,}:\\/\\/(\\S+\\/?)+$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^\\d+\\.\\d+\\.\\d+(-((rc|b|beta)\\d+|alpha)(\\.\\d{14})?)$",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^\\d+\\.\\d+\\.\\d+(-((rc|b|beta)\\d+|alpha)(\\.\\d{14})?)$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^\\d+\\.\\d+\\.\\d+(-rc\\d+)?$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^\\d+\\.\\d+\\.\\d+(-rc\\d+)?$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(?:[~\\-_\\/&\\.\\+]|\\w|%\\d+|\\s)+$",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(?:[~\\-_\\/&\\.\\+]|\\w|%\\d+|\\s)+$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(?:[\\w#!:\\.\\?\\+=&@$'~*,;\\/\\(\\)\\[\\]\\-]|%[0-9a-f]{2})+$",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^(?:[\\w#!:\\.\\?\\+=&@$'~*,;\\/\\(\\)\\[\\]\\-]|%[0-9a-f]{2})+$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(([1-9]?\\d|1\\d\\d|25[0-5]|2[0-4]\\d)\\.){3}([1-9]?\\d|1\\d\\d|25[0-5]|2[0-4]\\d)$",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^(([1-9]?\\d|1\\d\\d|25[0-5]|2[0-4]\\d)\\.){3}([1-9]?\\d|1\\d\\d|25[0-5]|2[0-4]\\d)$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(\\d{2}){3,7}$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(\\d{2}){3,7}$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[a-z]{2}(_.+)?$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[a-z]{2}(_.+)?$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\A(.+/)*?(\\d{2,4}-\\d{1,2}-\\d{1,2})-([^/]*)\\z",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\A(.+/)*?(\\d{2,4}-\\d{1,2}-\\d{1,2})-([^/]*)\\z",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^(.+/)*(\\d+-\\d+-\\d+)-(.*)$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(.+/)*(\\d+-\\d+-\\d+)-(.*)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(contactListName=)*(?<ContactListName>[^;]+)(;\\s?topicName=(?<TopicName>.+))?$",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(contactListName=)*(?<ContactListName>[^;]+)(;\\s?topicName=(?<TopicName>.+))?$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(\"[^\"]*(\"|$)|'[^']*('|$)|\\S)*\\s*",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(\"[^\"]*(\"|$)|'[^']*('|$)|\\S)*\\s*",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(?:.+/)*(.*)(\\.[^.]+)$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(?:.+/)*(.*)(\\.[^.]+)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\A[[:blank:]]*([-+]?)[[:blank:]]*((0[xX][0-9A-Fa-f]+)|(0?\\d+)((?:\\.\\d+)?(?:[eE]-?\\d+)?))[[:blank:]]*\\z",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\A[[:blank:]]*([-+]?)[[:blank:]]*((0[xX][0-9A-Fa-f]+)|(0?\\d+)((?:\\.\\d+)?(?:[eE]-?\\d+)?))[[:blank:]]*\\z",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^\\s*(\\d+(\\.\\d+)?)\\s*(mb|kb|mib|kib|gb|gib)\\s*$",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^\\s*(\\d+(\\.\\d+)?)\\s*(mb|kb|mib|kib|gb|gib)\\s*$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\s*(\\w+)\\s+(.+?)(\\s*#.*)?$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\s*(\\w+)\\s+(.+?)(\\s*#.*)?$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^\\s*(?<val>\\d+)(?:\\.\\d+)?\\s*(?<unit>[gmk]?)\\s*$",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^\\s*(?<val>\\d+)(?:\\.\\d+)?\\s*(?<unit>[gmk]?)\\s*$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^\\s*(type|url|debug)(\\s+(.+)\\s*)*$",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^\\s*(type|url|debug)(\\s+(.+)\\s*)*$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^.*(?:\\n\\s+\\*.*)+$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^.*(?:\\n\\s+\\*.*)+$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^\\s*((<|<=|>=|>|!=|==)\\s*)?v?\\d+((\\.\\d+((_|\\.)\\d+)?)?)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^\\s*((<|<=|>=|>|!=|==)\\s*)?v?\\d+((\\.\\d+((_|\\.)\\d+)?)?)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^\\s*(/\\*# sourceURL=\\S+? \\*/\\s*)?$",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^\\s*(/\\*# sourceURL=\\S+? \\*/\\s*)?$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^\\s*(local\\s*\\()?\\s*\\$\\[\\s*\\)?\\s*=\\s*0\\s*;[ \\t]*\\n",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^\\s*(local\\s*\\()?\\s*\\$\\[\\s*\\)?\\s*=\\s*0\\s*;[ \\t]*\\n",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^\\s*(==|!=|[<>]=?)?\\s*([0-9\\.]+)\\s*([kmg]i?)?\\s*$",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^\\s*(==|!=|[<>]=?)?\\s*([0-9\\.]+)\\s*([kmg]i?)?\\s*$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^\\s*(==|!=|[<>]=?|after|since|before|until)?\\s*(.+?)\\s*$",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^\\s*(==|!=|[<>]=?|after|since|before|until)?\\s*(.+?)\\s*$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^\\s*(?:static\\s+)?PHP_METHOD\\(\\s*\\w+\\s*,\\s*(\\w+)\\s*\\)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^\\s*(?:static\\s+)?PHP_METHOD\\(\\s*\\w+\\s*,\\s*(\\w+)\\s*\\)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^\\s*[-+]?((\\d*\\.\\d+)([eE][-+]?\\d+)?|inf|NaN|(\\d+)[eE][-+]?\\d+|\\d+\\.)$",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^\\s*[-+]?((\\d*\\.\\d+)([eE][-+]?\\d+)?|inf|NaN|(\\d+)[eE][-+]?\\d+|\\d+\\.)$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\s*-?(\\d{1,3}([,_]\\d{3})+)$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\s*-?(\\d{1,3}([,_]\\d{3})+)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\A[^/]*\\.(xcodeproj|xcworkspace)(/.+)?\\z",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\A[^/]*\\.(xcodeproj|xcworkspace)(/.+)?\\z",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^\\s*gem\\s+[\"']logstash-core[\"'](?:\\s*,\\s*[\"'][^\"^']+[\"'])?(?:\\s*,\\s*:path\\s*=>\\s*[\"']([^\"^']+)[\"'])?",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^\\s*gem\\s+[\"']logstash-core[\"'](?:\\s*,\\s*[\"'][^\"^']+[\"'])?(?:\\s*,\\s*:path\\s*=>\\s*[\"']([^\"^']+)[\"'])?",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^\\s*gem\\s+[\"']logstash-core-plugin-api[\"'](?:\\s*,\\s*[\"'][^\"^']+[\"'])?(?:\\s*,\\s*:path\\s*=>\\s*[\"']([^\"^']+)[\"'])?",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^\\s*gem\\s+[\"']logstash-core-plugin-api[\"'](?:\\s*,\\s*[\"'][^\"^']+[\"'])?(?:\\s*,\\s*:path\\s*=>\\s*[\"']([^\"^']+)[\"'])?",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11394usize,
        id: "32ff5f51acaa8c9f",
        pattern: "^[^\\s]+(?:(?: [^\\s]+){1,2})?$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Console/CommandCollection.php",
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
        index: 12265usize,
        id: "f54e57965f9e6c9c",
        pattern: "^\\s+/([^=]+)=?(.+)?",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/embldriver.pm",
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
        index: 12317usize,
        id: "29872dec4ebcfad0",
        pattern: "^\\w{2,}:\\/\\/(\\S+\\/?)+$",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/ccze-wordcolor.c",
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
        index: 11974usize,
        id: "f0e07cc004871a65",
        pattern: "^\\d+\\.\\d+\\.\\d+(-((rc|b|beta)\\d+|alpha)(\\.\\d{14})?)$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Version.php",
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
        index: 11977usize,
        id: "3991ea1d13836617",
        pattern: "^\\d+\\.\\d+\\.\\d+(-rc\\d+)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/task_helpers.rb",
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
        index: 9163usize,
        id: "88111b93e88082c0",
        pattern: "^(?:[~\\-_\\/&\\.\\+]|\\w|%\\d+|\\s)+$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Adapter/Meta/ShopUrlDataConfiguration.php",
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
        index: 9146usize,
        id: "f35cc76bcbb6a11a",
        pattern: "^(?:[\\w#!:\\.\\?\\+=&@$'~*,;\\/\\(\\)\\[\\]\\-]|%[0-9a-f]{2})+$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Component/Utility/UrlHelper.php",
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
        index: 8799usize,
        id: "5d0ba185ceb8d4d7",
        pattern: "^(([1-9]?\\d|1\\d\\d|25[0-5]|2[0-4]\\d)\\.){3}([1-9]?\\d|1\\d\\d|25[0-5]|2[0-4]\\d)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/http.php",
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
        index: 10002usize,
        id: "1775aa27367c9a62",
        pattern: "^(\\d{2}){3,7}$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Plugins/Transformations/Abs/DateFormatTransformationsPlugin.php",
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
        index: 11657usize,
        id: "b5598e9d66e7f60f",
        pattern: "^[a-z]{2}(_.+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Intl/Data/Util/LocaleScanner.php",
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
        index: 6984usize,
        id: "62d8086336bea776",
        pattern: "\\A(.+/)*?(\\d{2,4}-\\d{1,2}-\\d{1,2})-([^/]*)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/lib/jekyll/tags/post_url.rb",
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
        index: 8925usize,
        id: "b7ad90372779205a",
        pattern: "^(.+/)*(\\d+-\\d+-\\d+)-(.*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/lib/jekyll/tags/post_url.rb",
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
        index: 10124usize,
        id: "cea94dfbde9ce326",
        pattern: "^(contactListName=)*(?<ContactListName>[^;]+)(;\\s?topicName=(?<TopicName>.+))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Mail/Transport/SesTransport.php",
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
        index: 8737usize,
        id: "59bdaa4cc6ea5085",
        pattern: "^(\"[^\"]*(\"|$)|'[^']*('|$)|\\S)*\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 9058usize,
        id: "fbda2cc3a5418814",
        pattern: "^(?:.+/)*(.*)(\\.[^.]+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/lib/jekyll/document.rb",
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
        index: 7116usize,
        id: "0e4ad57e24428829",
        pattern: "\\A[[:blank:]]*([-+]?)[[:blank:]]*((0[xX][0-9A-Fa-f]+)|(0?\\d+)((?:\\.\\d+)?(?:[eE]-?\\d+)?))[[:blank:]]*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/patterns.rb",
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
        index: 12096usize,
        id: "cc4ba00bc50d80b3",
        pattern: "^\\s*(\\d+(\\.\\d+)?)\\s*(mb|kb|mib|kib|gb|gib)\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Controllers/Server/Variables/SetVariableController.php",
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
        index: 12107usize,
        id: "df8eb8f795721d54",
        pattern: "^\\s*(\\w+)\\s+(.+?)(\\s*#.*)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/file_serving/configuration/parser.rb",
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
        index: 12075usize,
        id: "e093a479ec9df354",
        pattern: "^\\s*(?<val>\\d+)(?:\\.\\d+)?\\s*(?<unit>[gmk]?)\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/Seldaek/monolog/blob/2a50ae6f387a6da963bf2e2662803a01517a58ca/src/Monolog/Utils.php",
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
        index: 12120usize,
        id: "4c760504f22beed9",
        pattern: "^\\s*(type|url|debug)(\\s+(.+)\\s*)*$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/network_device/config.rb",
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
        index: 10376usize,
        id: "a36305455e815ba4",
        pattern: "^.*(?:\\n\\s+\\*.*)+$",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/lib/PhpParser/Comment.php",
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
        index: 12038usize,
        id: "af011f1389df1599",
        pattern: "^\\s*((<|<=|>=|>|!=|==)\\s*)?v?\\d+((\\.\\d+((_|\\.)\\d+)?)?)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/Validator.pm",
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
        index: 12048usize,
        id: "a0e450f70a8e01b8",
        pattern: "^\\s*(/\\*# sourceURL=\\S+? \\*/\\s*)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/script-loader.php",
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
        index: 12116usize,
        id: "343acabc5d19a5de",
        pattern: "^\\s*(local\\s*\\()?\\s*\\$\\[\\s*\\)?\\s*=\\s*0\\s*;[ \\t]*\\n",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/utils/pl2pm.PL",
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
        index: 12049usize,
        id: "b9a84ad19139635a",
        pattern: "^\\s*(==|!=|[<>]=?)?\\s*([0-9\\.]+)\\s*([kmg]i?)?\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Finder/Comparator/NumberComparator.php",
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
        index: 12050usize,
        id: "ba5e998bf514791c",
        pattern: "^\\s*(==|!=|[<>]=?|after|since|before|until)?\\s*(.+?)\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Finder/Comparator/DateComparator.php",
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
        index: 12068usize,
        id: "fa9cfe659b5c1c29",
        pattern: "^\\s*(?:static\\s+)?PHP_METHOD\\(\\s*\\w+\\s*,\\s*(\\w+)\\s*\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/turbo-ext/bin/side-by-side.php",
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
        index: 12176usize,
        id: "be9668ac383686fb",
        pattern: "^\\s*[-+]?((\\d*\\.\\d+)([eE][-+]?\\d+)?|inf|NaN|(\\d+)[eE][-+]?\\d+|\\d+\\.)$",
        engine: "Rust fancy-regex",
        url: "https://github.com/nushell/nushell/blob/cf5390edc58b54397b2461b083f3fbe4cecb9c56/crates/nu-command/src/strings/detect_type.rs#L482",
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
        index: 12126usize,
        id: "2b763dc0165cb38f",
        pattern: "^\\s*-?(\\d{1,3}([,_]\\d{3})+)$",
        engine: "Rust fancy-regex",
        url: "https://github.com/nushell/nushell/blob/cf5390edc58b54397b2461b083f3fbe4cecb9c56/crates/nu-command/src/strings/detect_type.rs#L492",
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
        index: 7126usize,
        id: "039f02b63b358c34",
        pattern: "\\A[^/]*\\.(xcodeproj|xcworkspace)(/.+)?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/file_detector.rb",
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
        index: 12235usize,
        id: "4a4e34c9f35ee417",
        pattern: "^\\s*gem\\s+[\"']logstash-core[\"'](?:\\s*,\\s*[\"'][^\"^']+[\"'])?(?:\\s*,\\s*:path\\s*=>\\s*[\"']([^\"^']+)[\"'])?",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/rakelib/artifacts.rake",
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
        index: 12234usize,
        id: "eab7a469ddbfa732",
        pattern: "^\\s*gem\\s+[\"']logstash-core-plugin-api[\"'](?:\\s*,\\s*[\"'][^\"^']+[\"'])?(?:\\s*,\\s*:path\\s*=>\\s*[\"']([^\"^']+)[\"'])?",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/rakelib/artifacts.rake",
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
    fn setup_native_32ff5f51acaa8c9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32FF5F51ACAA8C9F,
        GROUP_NAME,
        "count_pcre_s_s_1_2_32ff5f51acaa8c9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32ff5f51acaa8c9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32ff5f51acaa8c9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32ff5f51acaa8c9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32ff5f51acaa8c9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32ff5f51acaa8c9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32ff5f51acaa8c9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32ff5f51acaa8c9f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32ff5f51acaa8c9f)]
    #[bench::space_run(args = (8usize), setup = setup_native_32ff5f51acaa8c9f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32ff5f51acaa8c9f)]
    #[bench::alternating(args = (10usize), setup = setup_native_32ff5f51acaa8c9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32ff5f51acaa8c9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32ff5f51acaa8c9f)]
    fn native_32ff5f51acaa8c9f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32ff5f51acaa8c9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32ff5f51acaa8c9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32FF5F51ACAA8C9F,
        GROUP_NAME,
        "count_rust_s_s_1_2_32ff5f51acaa8c9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32ff5f51acaa8c9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32ff5f51acaa8c9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32ff5f51acaa8c9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32ff5f51acaa8c9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32ff5f51acaa8c9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32ff5f51acaa8c9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32ff5f51acaa8c9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32ff5f51acaa8c9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32ff5f51acaa8c9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32ff5f51acaa8c9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32ff5f51acaa8c9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32ff5f51acaa8c9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32ff5f51acaa8c9f)]
    fn rust_32ff5f51acaa8c9f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32ff5f51acaa8c9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32ff5f51acaa8c9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32FF5F51ACAA8C9F,
        GROUP_NAME,
        "count_rust_s_s_1_2_32ff5f51acaa8c9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32ff5f51acaa8c9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32ff5f51acaa8c9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32ff5f51acaa8c9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32ff5f51acaa8c9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32ff5f51acaa8c9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32ff5f51acaa8c9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32ff5f51acaa8c9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32ff5f51acaa8c9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32ff5f51acaa8c9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32ff5f51acaa8c9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32ff5f51acaa8c9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32ff5f51acaa8c9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32ff5f51acaa8c9f)]
    fn reference_32ff5f51acaa8c9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32ff5f51acaa8c9f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f54e57965f9e6c9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F54E57965F9E6C9C, GROUP_NAME, "count_pcre_s_f54e57965f9e6c9c")]
    #[bench::empty(args = (0usize), setup = setup_native_f54e57965f9e6c9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f54e57965f9e6c9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f54e57965f9e6c9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f54e57965f9e6c9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f54e57965f9e6c9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f54e57965f9e6c9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f54e57965f9e6c9c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f54e57965f9e6c9c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f54e57965f9e6c9c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f54e57965f9e6c9c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f54e57965f9e6c9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f54e57965f9e6c9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f54e57965f9e6c9c)]
    fn native_f54e57965f9e6c9c(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f54e57965f9e6c9c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f54e57965f9e6c9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F54E57965F9E6C9C, GROUP_NAME, "count_rust_s_f54e57965f9e6c9c")]
    #[bench::empty(args = (0usize), setup = setup_rust_f54e57965f9e6c9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f54e57965f9e6c9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f54e57965f9e6c9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f54e57965f9e6c9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f54e57965f9e6c9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f54e57965f9e6c9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f54e57965f9e6c9c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f54e57965f9e6c9c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f54e57965f9e6c9c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f54e57965f9e6c9c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f54e57965f9e6c9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f54e57965f9e6c9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f54e57965f9e6c9c)]
    fn rust_f54e57965f9e6c9c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f54e57965f9e6c9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f54e57965f9e6c9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F54E57965F9E6C9C,
        GROUP_NAME,
        "count_rust_s_f54e57965f9e6c9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f54e57965f9e6c9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f54e57965f9e6c9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f54e57965f9e6c9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f54e57965f9e6c9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f54e57965f9e6c9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f54e57965f9e6c9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f54e57965f9e6c9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f54e57965f9e6c9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f54e57965f9e6c9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f54e57965f9e6c9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f54e57965f9e6c9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f54e57965f9e6c9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f54e57965f9e6c9c)]
    fn reference_f54e57965f9e6c9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f54e57965f9e6c9c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29872dec4ebcfad0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29872DEC4EBCFAD0,
        GROUP_NAME,
        "count_pcre_w_2_s_29872dec4ebcfad0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29872dec4ebcfad0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29872dec4ebcfad0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29872dec4ebcfad0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29872dec4ebcfad0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29872dec4ebcfad0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29872dec4ebcfad0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29872dec4ebcfad0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29872dec4ebcfad0)]
    #[bench::space_run(args = (8usize), setup = setup_native_29872dec4ebcfad0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29872dec4ebcfad0)]
    #[bench::alternating(args = (10usize), setup = setup_native_29872dec4ebcfad0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29872dec4ebcfad0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29872dec4ebcfad0)]
    fn native_29872dec4ebcfad0(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29872dec4ebcfad0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29872dec4ebcfad0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_29872DEC4EBCFAD0, GROUP_NAME, "count_rust_w_2_s_29872dec4ebcfad0")]
    #[bench::empty(args = (0usize), setup = setup_rust_29872dec4ebcfad0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29872dec4ebcfad0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29872dec4ebcfad0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29872dec4ebcfad0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29872dec4ebcfad0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29872dec4ebcfad0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29872dec4ebcfad0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29872dec4ebcfad0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29872dec4ebcfad0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29872dec4ebcfad0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29872dec4ebcfad0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29872dec4ebcfad0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29872dec4ebcfad0)]
    fn rust_29872dec4ebcfad0(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29872dec4ebcfad0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29872dec4ebcfad0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29872DEC4EBCFAD0,
        GROUP_NAME,
        "count_rust_w_2_s_29872dec4ebcfad0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29872dec4ebcfad0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29872dec4ebcfad0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29872dec4ebcfad0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29872dec4ebcfad0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29872dec4ebcfad0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29872dec4ebcfad0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29872dec4ebcfad0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29872dec4ebcfad0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29872dec4ebcfad0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29872dec4ebcfad0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29872dec4ebcfad0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29872dec4ebcfad0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29872dec4ebcfad0)]
    fn reference_29872dec4ebcfad0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29872dec4ebcfad0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0e07cc004871a65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0E07CC004871A65,
        GROUP_NAME,
        "count_pcre_d_d_d_rc_f0e07cc004871a65"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0e07cc004871a65)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0e07cc004871a65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0e07cc004871a65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0e07cc004871a65)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0e07cc004871a65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0e07cc004871a65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0e07cc004871a65)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0e07cc004871a65)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0e07cc004871a65)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0e07cc004871a65)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0e07cc004871a65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0e07cc004871a65)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0e07cc004871a65)]
    fn native_f0e07cc004871a65(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0e07cc004871a65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0e07cc004871a65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0E07CC004871A65,
        GROUP_NAME,
        "count_rust_d_d_d_rc_f0e07cc004871a65"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0e07cc004871a65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0e07cc004871a65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0e07cc004871a65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0e07cc004871a65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0e07cc004871a65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0e07cc004871a65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0e07cc004871a65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0e07cc004871a65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0e07cc004871a65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0e07cc004871a65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0e07cc004871a65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0e07cc004871a65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0e07cc004871a65)]
    fn rust_f0e07cc004871a65(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0e07cc004871a65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0e07cc004871a65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0E07CC004871A65,
        GROUP_NAME,
        "count_rust_d_d_d_rc_f0e07cc004871a65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0e07cc004871a65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0e07cc004871a65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0e07cc004871a65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0e07cc004871a65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0e07cc004871a65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0e07cc004871a65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0e07cc004871a65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0e07cc004871a65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0e07cc004871a65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0e07cc004871a65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0e07cc004871a65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0e07cc004871a65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0e07cc004871a65)]
    fn reference_f0e07cc004871a65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0e07cc004871a65"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3991ea1d13836617(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3991EA1D13836617,
        GROUP_NAME,
        "count_pcre_d_d_d_rc_3991ea1d13836617"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3991ea1d13836617)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3991ea1d13836617)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3991ea1d13836617)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3991ea1d13836617)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3991ea1d13836617)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3991ea1d13836617)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3991ea1d13836617)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3991ea1d13836617)]
    #[bench::space_run(args = (8usize), setup = setup_native_3991ea1d13836617)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3991ea1d13836617)]
    #[bench::alternating(args = (10usize), setup = setup_native_3991ea1d13836617)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3991ea1d13836617)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3991ea1d13836617)]
    fn native_3991ea1d13836617(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3991ea1d13836617"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3991ea1d13836617(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3991EA1D13836617,
        GROUP_NAME,
        "count_rust_d_d_d_rc_3991ea1d13836617"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3991ea1d13836617)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3991ea1d13836617)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3991ea1d13836617)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3991ea1d13836617)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3991ea1d13836617)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3991ea1d13836617)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3991ea1d13836617)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3991ea1d13836617)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3991ea1d13836617)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3991ea1d13836617)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3991ea1d13836617)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3991ea1d13836617)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3991ea1d13836617)]
    fn rust_3991ea1d13836617(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3991ea1d13836617"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3991ea1d13836617(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3991EA1D13836617,
        GROUP_NAME,
        "count_rust_d_d_d_rc_3991ea1d13836617"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3991ea1d13836617)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3991ea1d13836617)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3991ea1d13836617)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3991ea1d13836617)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3991ea1d13836617)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3991ea1d13836617)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3991ea1d13836617)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3991ea1d13836617)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3991ea1d13836617)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3991ea1d13836617)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3991ea1d13836617)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3991ea1d13836617)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3991ea1d13836617)]
    fn reference_3991ea1d13836617(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3991ea1d13836617"
        );
        std::hint::black_box(result)
    }
    fn setup_native_88111b93e88082c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_88111B93E88082C0,
        GROUP_NAME,
        "count_pcre_w_d_s_88111b93e88082c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_88111b93e88082c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_88111b93e88082c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_88111b93e88082c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_88111b93e88082c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_88111b93e88082c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_88111b93e88082c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_88111b93e88082c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_88111b93e88082c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_88111b93e88082c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_88111b93e88082c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_88111b93e88082c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_88111b93e88082c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_88111b93e88082c0)]
    fn native_88111b93e88082c0(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_88111b93e88082c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88111b93e88082c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_88111B93E88082C0, GROUP_NAME, "count_rust_w_d_s_88111b93e88082c0")]
    #[bench::empty(args = (0usize), setup = setup_rust_88111b93e88082c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88111b93e88082c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88111b93e88082c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88111b93e88082c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88111b93e88082c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88111b93e88082c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88111b93e88082c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88111b93e88082c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88111b93e88082c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88111b93e88082c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88111b93e88082c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88111b93e88082c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88111b93e88082c0)]
    fn rust_88111b93e88082c0(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88111b93e88082c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88111b93e88082c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88111B93E88082C0,
        GROUP_NAME,
        "count_rust_w_d_s_88111b93e88082c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88111b93e88082c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88111b93e88082c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88111b93e88082c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88111b93e88082c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88111b93e88082c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88111b93e88082c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88111b93e88082c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88111b93e88082c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88111b93e88082c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88111b93e88082c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88111b93e88082c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88111b93e88082c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88111b93e88082c0)]
    fn reference_88111b93e88082c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88111b93e88082c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f35cc76bcbb6a11a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F35CC76BCBB6A11A,
        GROUP_NAME,
        "count_pcre_w_0_9a_f_f35cc76bcbb6a11a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f35cc76bcbb6a11a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f35cc76bcbb6a11a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f35cc76bcbb6a11a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f35cc76bcbb6a11a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f35cc76bcbb6a11a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f35cc76bcbb6a11a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f35cc76bcbb6a11a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f35cc76bcbb6a11a)]
    #[bench::space_run(args = (8usize), setup = setup_native_f35cc76bcbb6a11a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f35cc76bcbb6a11a)]
    #[bench::alternating(args = (10usize), setup = setup_native_f35cc76bcbb6a11a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f35cc76bcbb6a11a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f35cc76bcbb6a11a)]
    fn native_f35cc76bcbb6a11a(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f35cc76bcbb6a11a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f35cc76bcbb6a11a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F35CC76BCBB6A11A,
        GROUP_NAME,
        "count_rust_w_0_9a_f_f35cc76bcbb6a11a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f35cc76bcbb6a11a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f35cc76bcbb6a11a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f35cc76bcbb6a11a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f35cc76bcbb6a11a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f35cc76bcbb6a11a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f35cc76bcbb6a11a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f35cc76bcbb6a11a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f35cc76bcbb6a11a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f35cc76bcbb6a11a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f35cc76bcbb6a11a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f35cc76bcbb6a11a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f35cc76bcbb6a11a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f35cc76bcbb6a11a)]
    fn rust_f35cc76bcbb6a11a(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f35cc76bcbb6a11a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f35cc76bcbb6a11a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F35CC76BCBB6A11A,
        GROUP_NAME,
        "count_rust_w_0_9a_f_f35cc76bcbb6a11a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f35cc76bcbb6a11a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f35cc76bcbb6a11a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f35cc76bcbb6a11a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f35cc76bcbb6a11a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f35cc76bcbb6a11a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f35cc76bcbb6a11a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f35cc76bcbb6a11a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f35cc76bcbb6a11a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f35cc76bcbb6a11a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f35cc76bcbb6a11a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f35cc76bcbb6a11a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f35cc76bcbb6a11a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f35cc76bcbb6a11a)]
    fn reference_f35cc76bcbb6a11a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f35cc76bcbb6a11a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5d0ba185ceb8d4d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5D0BA185CEB8D4D7,
        GROUP_NAME,
        "count_pcre_1_9_d_1_5d0ba185ceb8d4d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5d0ba185ceb8d4d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5d0ba185ceb8d4d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5d0ba185ceb8d4d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5d0ba185ceb8d4d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5d0ba185ceb8d4d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5d0ba185ceb8d4d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5d0ba185ceb8d4d7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5d0ba185ceb8d4d7)]
    #[bench::space_run(args = (8usize), setup = setup_native_5d0ba185ceb8d4d7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5d0ba185ceb8d4d7)]
    #[bench::alternating(args = (10usize), setup = setup_native_5d0ba185ceb8d4d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5d0ba185ceb8d4d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5d0ba185ceb8d4d7)]
    fn native_5d0ba185ceb8d4d7(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5d0ba185ceb8d4d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d0ba185ceb8d4d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D0BA185CEB8D4D7,
        GROUP_NAME,
        "count_rust_1_9_d_1_5d0ba185ceb8d4d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d0ba185ceb8d4d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d0ba185ceb8d4d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d0ba185ceb8d4d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d0ba185ceb8d4d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d0ba185ceb8d4d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d0ba185ceb8d4d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d0ba185ceb8d4d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d0ba185ceb8d4d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d0ba185ceb8d4d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d0ba185ceb8d4d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d0ba185ceb8d4d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d0ba185ceb8d4d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d0ba185ceb8d4d7)]
    fn rust_5d0ba185ceb8d4d7(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d0ba185ceb8d4d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d0ba185ceb8d4d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D0BA185CEB8D4D7,
        GROUP_NAME,
        "count_rust_1_9_d_1_5d0ba185ceb8d4d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d0ba185ceb8d4d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d0ba185ceb8d4d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d0ba185ceb8d4d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d0ba185ceb8d4d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d0ba185ceb8d4d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d0ba185ceb8d4d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d0ba185ceb8d4d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d0ba185ceb8d4d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d0ba185ceb8d4d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d0ba185ceb8d4d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d0ba185ceb8d4d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d0ba185ceb8d4d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d0ba185ceb8d4d7)]
    fn reference_5d0ba185ceb8d4d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d0ba185ceb8d4d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1775aa27367c9a62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1775AA27367C9A62,
        GROUP_NAME,
        "count_pcre_d_2_3_7_1775aa27367c9a62"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1775aa27367c9a62)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1775aa27367c9a62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1775aa27367c9a62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1775aa27367c9a62)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1775aa27367c9a62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1775aa27367c9a62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1775aa27367c9a62)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1775aa27367c9a62)]
    #[bench::space_run(args = (8usize), setup = setup_native_1775aa27367c9a62)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1775aa27367c9a62)]
    #[bench::alternating(args = (10usize), setup = setup_native_1775aa27367c9a62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1775aa27367c9a62)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1775aa27367c9a62)]
    fn native_1775aa27367c9a62(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1775aa27367c9a62"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1775aa27367c9a62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1775AA27367C9A62,
        GROUP_NAME,
        "count_rust_d_2_3_7_1775aa27367c9a62"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1775aa27367c9a62)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1775aa27367c9a62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1775aa27367c9a62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1775aa27367c9a62)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1775aa27367c9a62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1775aa27367c9a62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1775aa27367c9a62)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1775aa27367c9a62)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1775aa27367c9a62)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1775aa27367c9a62)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1775aa27367c9a62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1775aa27367c9a62)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1775aa27367c9a62)]
    fn rust_1775aa27367c9a62(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1775aa27367c9a62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1775aa27367c9a62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1775AA27367C9A62,
        GROUP_NAME,
        "count_rust_d_2_3_7_1775aa27367c9a62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1775aa27367c9a62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1775aa27367c9a62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1775aa27367c9a62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1775aa27367c9a62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1775aa27367c9a62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1775aa27367c9a62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1775aa27367c9a62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1775aa27367c9a62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1775aa27367c9a62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1775aa27367c9a62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1775aa27367c9a62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1775aa27367c9a62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1775aa27367c9a62)]
    fn reference_1775aa27367c9a62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1775aa27367c9a62"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5598e9d66e7f60f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5598E9D66E7F60F,
        GROUP_NAME,
        "count_pcre_a_z_2_b5598e9d66e7f60f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5598e9d66e7f60f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5598e9d66e7f60f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5598e9d66e7f60f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5598e9d66e7f60f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5598e9d66e7f60f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5598e9d66e7f60f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5598e9d66e7f60f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5598e9d66e7f60f)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5598e9d66e7f60f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5598e9d66e7f60f)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5598e9d66e7f60f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5598e9d66e7f60f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5598e9d66e7f60f)]
    fn native_b5598e9d66e7f60f(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5598e9d66e7f60f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5598e9d66e7f60f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B5598E9D66E7F60F, GROUP_NAME, "count_rust_a_z_2_b5598e9d66e7f60f")]
    #[bench::empty(args = (0usize), setup = setup_rust_b5598e9d66e7f60f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5598e9d66e7f60f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5598e9d66e7f60f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5598e9d66e7f60f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5598e9d66e7f60f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5598e9d66e7f60f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5598e9d66e7f60f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5598e9d66e7f60f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5598e9d66e7f60f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5598e9d66e7f60f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5598e9d66e7f60f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5598e9d66e7f60f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5598e9d66e7f60f)]
    fn rust_b5598e9d66e7f60f(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5598e9d66e7f60f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5598e9d66e7f60f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5598E9D66E7F60F,
        GROUP_NAME,
        "count_rust_a_z_2_b5598e9d66e7f60f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5598e9d66e7f60f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5598e9d66e7f60f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5598e9d66e7f60f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5598e9d66e7f60f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5598e9d66e7f60f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5598e9d66e7f60f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5598e9d66e7f60f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5598e9d66e7f60f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5598e9d66e7f60f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5598e9d66e7f60f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5598e9d66e7f60f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5598e9d66e7f60f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5598e9d66e7f60f)]
    fn reference_b5598e9d66e7f60f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5598e9d66e7f60f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62d8086336bea776(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62D8086336BEA776,
        GROUP_NAME,
        "count_pcre_a_d_2_4_62d8086336bea776"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62d8086336bea776)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62d8086336bea776)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62d8086336bea776)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62d8086336bea776)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62d8086336bea776)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62d8086336bea776)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62d8086336bea776)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62d8086336bea776)]
    #[bench::space_run(args = (8usize), setup = setup_native_62d8086336bea776)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62d8086336bea776)]
    #[bench::alternating(args = (10usize), setup = setup_native_62d8086336bea776)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62d8086336bea776)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62d8086336bea776)]
    fn native_62d8086336bea776(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62d8086336bea776"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62d8086336bea776(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62D8086336BEA776,
        GROUP_NAME,
        "count_rust_a_d_2_4_62d8086336bea776"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62d8086336bea776)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62d8086336bea776)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62d8086336bea776)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62d8086336bea776)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62d8086336bea776)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62d8086336bea776)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62d8086336bea776)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62d8086336bea776)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62d8086336bea776)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62d8086336bea776)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62d8086336bea776)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62d8086336bea776)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62d8086336bea776)]
    fn rust_62d8086336bea776(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62d8086336bea776"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62d8086336bea776(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62D8086336BEA776,
        GROUP_NAME,
        "count_rust_a_d_2_4_62d8086336bea776"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62d8086336bea776)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62d8086336bea776)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62d8086336bea776)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62d8086336bea776)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62d8086336bea776)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62d8086336bea776)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62d8086336bea776)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62d8086336bea776)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62d8086336bea776)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62d8086336bea776)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62d8086336bea776)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62d8086336bea776)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62d8086336bea776)]
    fn reference_62d8086336bea776(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62d8086336bea776"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b7ad90372779205a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B7AD90372779205A,
        GROUP_NAME,
        "count_pcre_d_d_d_b7ad90372779205a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b7ad90372779205a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b7ad90372779205a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b7ad90372779205a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b7ad90372779205a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b7ad90372779205a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b7ad90372779205a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b7ad90372779205a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b7ad90372779205a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b7ad90372779205a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b7ad90372779205a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b7ad90372779205a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b7ad90372779205a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b7ad90372779205a)]
    fn native_b7ad90372779205a(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b7ad90372779205a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7ad90372779205a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B7AD90372779205A, GROUP_NAME, "count_rust_d_d_d_b7ad90372779205a")]
    #[bench::empty(args = (0usize), setup = setup_rust_b7ad90372779205a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7ad90372779205a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7ad90372779205a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7ad90372779205a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7ad90372779205a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7ad90372779205a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7ad90372779205a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7ad90372779205a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7ad90372779205a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7ad90372779205a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7ad90372779205a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7ad90372779205a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7ad90372779205a)]
    fn rust_b7ad90372779205a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7ad90372779205a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7ad90372779205a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7AD90372779205A,
        GROUP_NAME,
        "count_rust_d_d_d_b7ad90372779205a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7ad90372779205a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7ad90372779205a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7ad90372779205a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7ad90372779205a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7ad90372779205a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7ad90372779205a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7ad90372779205a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7ad90372779205a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7ad90372779205a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7ad90372779205a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7ad90372779205a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7ad90372779205a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7ad90372779205a)]
    fn reference_b7ad90372779205a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7ad90372779205a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cea94dfbde9ce326(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CEA94DFBDE9CE326,
        GROUP_NAME,
        "count_pcre_contactlistname_contactlistn_cea94dfbde9ce326"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cea94dfbde9ce326)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cea94dfbde9ce326)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cea94dfbde9ce326)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cea94dfbde9ce326)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cea94dfbde9ce326)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cea94dfbde9ce326)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cea94dfbde9ce326)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cea94dfbde9ce326)]
    #[bench::space_run(args = (8usize), setup = setup_native_cea94dfbde9ce326)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cea94dfbde9ce326)]
    #[bench::alternating(args = (10usize), setup = setup_native_cea94dfbde9ce326)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cea94dfbde9ce326)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cea94dfbde9ce326)]
    fn native_cea94dfbde9ce326(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cea94dfbde9ce326"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cea94dfbde9ce326(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEA94DFBDE9CE326,
        GROUP_NAME,
        "count_rust_contactlistname_contactlistn_cea94dfbde9ce326"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cea94dfbde9ce326)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cea94dfbde9ce326)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cea94dfbde9ce326)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cea94dfbde9ce326)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cea94dfbde9ce326)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cea94dfbde9ce326)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cea94dfbde9ce326)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cea94dfbde9ce326)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cea94dfbde9ce326)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cea94dfbde9ce326)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cea94dfbde9ce326)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cea94dfbde9ce326)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cea94dfbde9ce326)]
    fn rust_cea94dfbde9ce326(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cea94dfbde9ce326"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cea94dfbde9ce326(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEA94DFBDE9CE326,
        GROUP_NAME,
        "count_rust_contactlistname_contactlistn_cea94dfbde9ce326"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cea94dfbde9ce326)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cea94dfbde9ce326)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cea94dfbde9ce326)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cea94dfbde9ce326)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cea94dfbde9ce326)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cea94dfbde9ce326)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cea94dfbde9ce326)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cea94dfbde9ce326)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cea94dfbde9ce326)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cea94dfbde9ce326)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cea94dfbde9ce326)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cea94dfbde9ce326)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cea94dfbde9ce326)]
    fn reference_cea94dfbde9ce326(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cea94dfbde9ce326"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59bdaa4cc6ea5085(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_59BDAA4CC6EA5085, GROUP_NAME, "count_pcre_s_s_59bdaa4cc6ea5085")]
    #[bench::empty(args = (0usize), setup = setup_native_59bdaa4cc6ea5085)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59bdaa4cc6ea5085)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59bdaa4cc6ea5085)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59bdaa4cc6ea5085)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59bdaa4cc6ea5085)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59bdaa4cc6ea5085)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59bdaa4cc6ea5085)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59bdaa4cc6ea5085)]
    #[bench::space_run(args = (8usize), setup = setup_native_59bdaa4cc6ea5085)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59bdaa4cc6ea5085)]
    #[bench::alternating(args = (10usize), setup = setup_native_59bdaa4cc6ea5085)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59bdaa4cc6ea5085)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59bdaa4cc6ea5085)]
    fn native_59bdaa4cc6ea5085(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59bdaa4cc6ea5085"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59bdaa4cc6ea5085(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_59BDAA4CC6EA5085, GROUP_NAME, "count_rust_s_s_59bdaa4cc6ea5085")]
    #[bench::empty(args = (0usize), setup = setup_rust_59bdaa4cc6ea5085)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59bdaa4cc6ea5085)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59bdaa4cc6ea5085)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59bdaa4cc6ea5085)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59bdaa4cc6ea5085)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59bdaa4cc6ea5085)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59bdaa4cc6ea5085)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59bdaa4cc6ea5085)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59bdaa4cc6ea5085)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59bdaa4cc6ea5085)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59bdaa4cc6ea5085)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59bdaa4cc6ea5085)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59bdaa4cc6ea5085)]
    fn rust_59bdaa4cc6ea5085(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59bdaa4cc6ea5085"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59bdaa4cc6ea5085(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59BDAA4CC6EA5085,
        GROUP_NAME,
        "count_rust_s_s_59bdaa4cc6ea5085"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59bdaa4cc6ea5085)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59bdaa4cc6ea5085)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59bdaa4cc6ea5085)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59bdaa4cc6ea5085)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59bdaa4cc6ea5085)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59bdaa4cc6ea5085)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59bdaa4cc6ea5085)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59bdaa4cc6ea5085)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59bdaa4cc6ea5085)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59bdaa4cc6ea5085)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59bdaa4cc6ea5085)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59bdaa4cc6ea5085)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59bdaa4cc6ea5085)]
    fn reference_59bdaa4cc6ea5085(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59bdaa4cc6ea5085"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbda2cc3a5418814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBDA2CC3A5418814,
        GROUP_NAME,
        "count_pcre_pattern_fbda2cc3a5418814"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbda2cc3a5418814)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbda2cc3a5418814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbda2cc3a5418814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbda2cc3a5418814)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbda2cc3a5418814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbda2cc3a5418814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbda2cc3a5418814)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbda2cc3a5418814)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbda2cc3a5418814)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbda2cc3a5418814)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbda2cc3a5418814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbda2cc3a5418814)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbda2cc3a5418814)]
    fn native_fbda2cc3a5418814(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbda2cc3a5418814"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbda2cc3a5418814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBDA2CC3A5418814,
        GROUP_NAME,
        "count_rust_pattern_fbda2cc3a5418814"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbda2cc3a5418814)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbda2cc3a5418814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbda2cc3a5418814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbda2cc3a5418814)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbda2cc3a5418814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbda2cc3a5418814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbda2cc3a5418814)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbda2cc3a5418814)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbda2cc3a5418814)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbda2cc3a5418814)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbda2cc3a5418814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbda2cc3a5418814)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbda2cc3a5418814)]
    fn rust_fbda2cc3a5418814(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbda2cc3a5418814"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbda2cc3a5418814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBDA2CC3A5418814,
        GROUP_NAME,
        "count_rust_pattern_fbda2cc3a5418814"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbda2cc3a5418814)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbda2cc3a5418814)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbda2cc3a5418814)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbda2cc3a5418814)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbda2cc3a5418814)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbda2cc3a5418814)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbda2cc3a5418814)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbda2cc3a5418814)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbda2cc3a5418814)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbda2cc3a5418814)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbda2cc3a5418814)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbda2cc3a5418814)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbda2cc3a5418814)]
    fn reference_fbda2cc3a5418814(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbda2cc3a5418814"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e4ad57e24428829(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E4AD57E24428829,
        GROUP_NAME,
        "count_pcre_a_blank_blank_0_0e4ad57e24428829"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e4ad57e24428829)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e4ad57e24428829)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e4ad57e24428829)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e4ad57e24428829)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e4ad57e24428829)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e4ad57e24428829)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e4ad57e24428829)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e4ad57e24428829)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e4ad57e24428829)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e4ad57e24428829)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e4ad57e24428829)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e4ad57e24428829)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e4ad57e24428829)]
    fn native_0e4ad57e24428829(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e4ad57e24428829"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e4ad57e24428829(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E4AD57E24428829,
        GROUP_NAME,
        "count_rust_a_blank_blank_0_0e4ad57e24428829"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e4ad57e24428829)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e4ad57e24428829)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e4ad57e24428829)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e4ad57e24428829)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e4ad57e24428829)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e4ad57e24428829)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e4ad57e24428829)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e4ad57e24428829)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e4ad57e24428829)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e4ad57e24428829)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e4ad57e24428829)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e4ad57e24428829)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e4ad57e24428829)]
    fn rust_0e4ad57e24428829(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e4ad57e24428829"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e4ad57e24428829(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E4AD57E24428829,
        GROUP_NAME,
        "count_rust_a_blank_blank_0_0e4ad57e24428829"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e4ad57e24428829)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e4ad57e24428829)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e4ad57e24428829)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e4ad57e24428829)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e4ad57e24428829)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e4ad57e24428829)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e4ad57e24428829)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e4ad57e24428829)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e4ad57e24428829)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e4ad57e24428829)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e4ad57e24428829)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e4ad57e24428829)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e4ad57e24428829)]
    fn reference_0e4ad57e24428829(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e4ad57e24428829"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc4ba00bc50d80b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC4BA00BC50D80B3,
        GROUP_NAME,
        "count_pcre_s_d_d_s_cc4ba00bc50d80b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc4ba00bc50d80b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc4ba00bc50d80b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc4ba00bc50d80b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc4ba00bc50d80b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc4ba00bc50d80b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc4ba00bc50d80b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc4ba00bc50d80b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc4ba00bc50d80b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc4ba00bc50d80b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc4ba00bc50d80b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc4ba00bc50d80b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc4ba00bc50d80b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc4ba00bc50d80b3)]
    fn native_cc4ba00bc50d80b3(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc4ba00bc50d80b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc4ba00bc50d80b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC4BA00BC50D80B3,
        GROUP_NAME,
        "count_rust_s_d_d_s_cc4ba00bc50d80b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc4ba00bc50d80b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc4ba00bc50d80b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc4ba00bc50d80b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc4ba00bc50d80b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc4ba00bc50d80b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc4ba00bc50d80b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc4ba00bc50d80b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc4ba00bc50d80b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc4ba00bc50d80b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc4ba00bc50d80b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc4ba00bc50d80b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc4ba00bc50d80b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc4ba00bc50d80b3)]
    fn rust_cc4ba00bc50d80b3(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc4ba00bc50d80b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc4ba00bc50d80b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC4BA00BC50D80B3,
        GROUP_NAME,
        "count_rust_s_d_d_s_cc4ba00bc50d80b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc4ba00bc50d80b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc4ba00bc50d80b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc4ba00bc50d80b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc4ba00bc50d80b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc4ba00bc50d80b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc4ba00bc50d80b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc4ba00bc50d80b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc4ba00bc50d80b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc4ba00bc50d80b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc4ba00bc50d80b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc4ba00bc50d80b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc4ba00bc50d80b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc4ba00bc50d80b3)]
    fn reference_cc4ba00bc50d80b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc4ba00bc50d80b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df8eb8f795721d54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF8EB8F795721D54,
        GROUP_NAME,
        "count_pcre_s_w_s_s_df8eb8f795721d54"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df8eb8f795721d54)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df8eb8f795721d54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df8eb8f795721d54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df8eb8f795721d54)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df8eb8f795721d54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df8eb8f795721d54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df8eb8f795721d54)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df8eb8f795721d54)]
    #[bench::space_run(args = (8usize), setup = setup_native_df8eb8f795721d54)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df8eb8f795721d54)]
    #[bench::alternating(args = (10usize), setup = setup_native_df8eb8f795721d54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df8eb8f795721d54)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df8eb8f795721d54)]
    fn native_df8eb8f795721d54(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df8eb8f795721d54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df8eb8f795721d54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF8EB8F795721D54,
        GROUP_NAME,
        "count_rust_s_w_s_s_df8eb8f795721d54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df8eb8f795721d54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df8eb8f795721d54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df8eb8f795721d54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df8eb8f795721d54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df8eb8f795721d54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df8eb8f795721d54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df8eb8f795721d54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df8eb8f795721d54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df8eb8f795721d54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df8eb8f795721d54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df8eb8f795721d54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df8eb8f795721d54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df8eb8f795721d54)]
    fn rust_df8eb8f795721d54(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df8eb8f795721d54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df8eb8f795721d54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF8EB8F795721D54,
        GROUP_NAME,
        "count_rust_s_w_s_s_df8eb8f795721d54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df8eb8f795721d54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df8eb8f795721d54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df8eb8f795721d54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df8eb8f795721d54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df8eb8f795721d54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df8eb8f795721d54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df8eb8f795721d54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df8eb8f795721d54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df8eb8f795721d54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df8eb8f795721d54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df8eb8f795721d54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df8eb8f795721d54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df8eb8f795721d54)]
    fn reference_df8eb8f795721d54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df8eb8f795721d54"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e093a479ec9df354(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E093A479EC9DF354,
        GROUP_NAME,
        "count_pcre_s_val_d_d_e093a479ec9df354"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e093a479ec9df354)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e093a479ec9df354)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e093a479ec9df354)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e093a479ec9df354)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e093a479ec9df354)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e093a479ec9df354)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e093a479ec9df354)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e093a479ec9df354)]
    #[bench::space_run(args = (8usize), setup = setup_native_e093a479ec9df354)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e093a479ec9df354)]
    #[bench::alternating(args = (10usize), setup = setup_native_e093a479ec9df354)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e093a479ec9df354)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e093a479ec9df354)]
    fn native_e093a479ec9df354(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e093a479ec9df354"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e093a479ec9df354(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E093A479EC9DF354,
        GROUP_NAME,
        "count_rust_s_val_d_d_e093a479ec9df354"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e093a479ec9df354)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e093a479ec9df354)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e093a479ec9df354)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e093a479ec9df354)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e093a479ec9df354)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e093a479ec9df354)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e093a479ec9df354)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e093a479ec9df354)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e093a479ec9df354)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e093a479ec9df354)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e093a479ec9df354)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e093a479ec9df354)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e093a479ec9df354)]
    fn rust_e093a479ec9df354(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e093a479ec9df354"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e093a479ec9df354(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E093A479EC9DF354,
        GROUP_NAME,
        "count_rust_s_val_d_d_e093a479ec9df354"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e093a479ec9df354)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e093a479ec9df354)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e093a479ec9df354)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e093a479ec9df354)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e093a479ec9df354)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e093a479ec9df354)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e093a479ec9df354)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e093a479ec9df354)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e093a479ec9df354)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e093a479ec9df354)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e093a479ec9df354)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e093a479ec9df354)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e093a479ec9df354)]
    fn reference_e093a479ec9df354(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e093a479ec9df354"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c760504f22beed9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C760504F22BEED9,
        GROUP_NAME,
        "count_pcre_s_type_url_debug_4c760504f22beed9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c760504f22beed9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c760504f22beed9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c760504f22beed9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c760504f22beed9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c760504f22beed9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c760504f22beed9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c760504f22beed9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c760504f22beed9)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c760504f22beed9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c760504f22beed9)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c760504f22beed9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c760504f22beed9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c760504f22beed9)]
    fn native_4c760504f22beed9(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c760504f22beed9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c760504f22beed9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C760504F22BEED9,
        GROUP_NAME,
        "count_rust_s_type_url_debug_4c760504f22beed9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c760504f22beed9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c760504f22beed9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c760504f22beed9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c760504f22beed9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c760504f22beed9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c760504f22beed9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c760504f22beed9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c760504f22beed9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c760504f22beed9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c760504f22beed9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c760504f22beed9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c760504f22beed9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c760504f22beed9)]
    fn rust_4c760504f22beed9(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c760504f22beed9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c760504f22beed9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C760504F22BEED9,
        GROUP_NAME,
        "count_rust_s_type_url_debug_4c760504f22beed9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c760504f22beed9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c760504f22beed9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c760504f22beed9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c760504f22beed9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c760504f22beed9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c760504f22beed9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c760504f22beed9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c760504f22beed9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c760504f22beed9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c760504f22beed9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c760504f22beed9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c760504f22beed9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c760504f22beed9)]
    fn reference_4c760504f22beed9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c760504f22beed9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a36305455e815ba4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A36305455E815BA4, GROUP_NAME, "count_pcre_n_s_a36305455e815ba4")]
    #[bench::empty(args = (0usize), setup = setup_native_a36305455e815ba4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a36305455e815ba4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a36305455e815ba4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a36305455e815ba4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a36305455e815ba4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a36305455e815ba4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a36305455e815ba4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a36305455e815ba4)]
    #[bench::space_run(args = (8usize), setup = setup_native_a36305455e815ba4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a36305455e815ba4)]
    #[bench::alternating(args = (10usize), setup = setup_native_a36305455e815ba4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a36305455e815ba4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a36305455e815ba4)]
    fn native_a36305455e815ba4(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a36305455e815ba4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a36305455e815ba4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A36305455E815BA4, GROUP_NAME, "count_rust_n_s_a36305455e815ba4")]
    #[bench::empty(args = (0usize), setup = setup_rust_a36305455e815ba4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a36305455e815ba4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a36305455e815ba4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a36305455e815ba4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a36305455e815ba4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a36305455e815ba4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a36305455e815ba4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a36305455e815ba4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a36305455e815ba4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a36305455e815ba4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a36305455e815ba4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a36305455e815ba4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a36305455e815ba4)]
    fn rust_a36305455e815ba4(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a36305455e815ba4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a36305455e815ba4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A36305455E815BA4,
        GROUP_NAME,
        "count_rust_n_s_a36305455e815ba4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a36305455e815ba4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a36305455e815ba4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a36305455e815ba4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a36305455e815ba4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a36305455e815ba4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a36305455e815ba4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a36305455e815ba4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a36305455e815ba4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a36305455e815ba4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a36305455e815ba4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a36305455e815ba4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a36305455e815ba4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a36305455e815ba4)]
    fn reference_a36305455e815ba4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a36305455e815ba4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af011f1389df1599(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF011F1389DF1599,
        GROUP_NAME,
        "count_pcre_s_s_v_d_af011f1389df1599"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af011f1389df1599)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af011f1389df1599)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af011f1389df1599)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af011f1389df1599)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af011f1389df1599)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af011f1389df1599)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af011f1389df1599)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af011f1389df1599)]
    #[bench::space_run(args = (8usize), setup = setup_native_af011f1389df1599)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af011f1389df1599)]
    #[bench::alternating(args = (10usize), setup = setup_native_af011f1389df1599)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af011f1389df1599)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af011f1389df1599)]
    fn native_af011f1389df1599(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af011f1389df1599"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af011f1389df1599(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF011F1389DF1599,
        GROUP_NAME,
        "count_rust_s_s_v_d_af011f1389df1599"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af011f1389df1599)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af011f1389df1599)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af011f1389df1599)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af011f1389df1599)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af011f1389df1599)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af011f1389df1599)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af011f1389df1599)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af011f1389df1599)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af011f1389df1599)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af011f1389df1599)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af011f1389df1599)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af011f1389df1599)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af011f1389df1599)]
    fn rust_af011f1389df1599(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af011f1389df1599"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af011f1389df1599(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF011F1389DF1599,
        GROUP_NAME,
        "count_rust_s_s_v_d_af011f1389df1599"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af011f1389df1599)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af011f1389df1599)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af011f1389df1599)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af011f1389df1599)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af011f1389df1599)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af011f1389df1599)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af011f1389df1599)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af011f1389df1599)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af011f1389df1599)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af011f1389df1599)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af011f1389df1599)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af011f1389df1599)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af011f1389df1599)]
    fn reference_af011f1389df1599(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af011f1389df1599"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a0e450f70a8e01b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A0E450F70A8E01B8,
        GROUP_NAME,
        "count_pcre_s_sourceurl_s_s_a0e450f70a8e01b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a0e450f70a8e01b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a0e450f70a8e01b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a0e450f70a8e01b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a0e450f70a8e01b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a0e450f70a8e01b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a0e450f70a8e01b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a0e450f70a8e01b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a0e450f70a8e01b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_a0e450f70a8e01b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a0e450f70a8e01b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_a0e450f70a8e01b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a0e450f70a8e01b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a0e450f70a8e01b8)]
    fn native_a0e450f70a8e01b8(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a0e450f70a8e01b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0e450f70a8e01b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0E450F70A8E01B8,
        GROUP_NAME,
        "count_rust_s_sourceurl_s_s_a0e450f70a8e01b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0e450f70a8e01b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0e450f70a8e01b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0e450f70a8e01b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0e450f70a8e01b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0e450f70a8e01b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0e450f70a8e01b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0e450f70a8e01b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0e450f70a8e01b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0e450f70a8e01b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0e450f70a8e01b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0e450f70a8e01b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0e450f70a8e01b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0e450f70a8e01b8)]
    fn rust_a0e450f70a8e01b8(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0e450f70a8e01b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0e450f70a8e01b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0E450F70A8E01B8,
        GROUP_NAME,
        "count_rust_s_sourceurl_s_s_a0e450f70a8e01b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0e450f70a8e01b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0e450f70a8e01b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0e450f70a8e01b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0e450f70a8e01b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0e450f70a8e01b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0e450f70a8e01b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0e450f70a8e01b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0e450f70a8e01b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0e450f70a8e01b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0e450f70a8e01b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0e450f70a8e01b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0e450f70a8e01b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0e450f70a8e01b8)]
    fn reference_a0e450f70a8e01b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0e450f70a8e01b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_343acabc5d19a5de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_343ACABC5D19A5DE,
        GROUP_NAME,
        "count_pcre_s_local_s_s_343acabc5d19a5de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_343acabc5d19a5de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_343acabc5d19a5de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_343acabc5d19a5de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_343acabc5d19a5de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_343acabc5d19a5de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_343acabc5d19a5de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_343acabc5d19a5de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_343acabc5d19a5de)]
    #[bench::space_run(args = (8usize), setup = setup_native_343acabc5d19a5de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_343acabc5d19a5de)]
    #[bench::alternating(args = (10usize), setup = setup_native_343acabc5d19a5de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_343acabc5d19a5de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_343acabc5d19a5de)]
    fn native_343acabc5d19a5de(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_343acabc5d19a5de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_343acabc5d19a5de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_343ACABC5D19A5DE,
        GROUP_NAME,
        "count_rust_s_local_s_s_343acabc5d19a5de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_343acabc5d19a5de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_343acabc5d19a5de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_343acabc5d19a5de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_343acabc5d19a5de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_343acabc5d19a5de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_343acabc5d19a5de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_343acabc5d19a5de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_343acabc5d19a5de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_343acabc5d19a5de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_343acabc5d19a5de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_343acabc5d19a5de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_343acabc5d19a5de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_343acabc5d19a5de)]
    fn rust_343acabc5d19a5de(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_343acabc5d19a5de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_343acabc5d19a5de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_343ACABC5D19A5DE,
        GROUP_NAME,
        "count_rust_s_local_s_s_343acabc5d19a5de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_343acabc5d19a5de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_343acabc5d19a5de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_343acabc5d19a5de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_343acabc5d19a5de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_343acabc5d19a5de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_343acabc5d19a5de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_343acabc5d19a5de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_343acabc5d19a5de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_343acabc5d19a5de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_343acabc5d19a5de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_343acabc5d19a5de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_343acabc5d19a5de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_343acabc5d19a5de)]
    fn reference_343acabc5d19a5de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_343acabc5d19a5de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b9a84ad19139635a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B9A84AD19139635A,
        GROUP_NAME,
        "count_pcre_s_s_0_9_b9a84ad19139635a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b9a84ad19139635a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b9a84ad19139635a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b9a84ad19139635a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b9a84ad19139635a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b9a84ad19139635a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b9a84ad19139635a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b9a84ad19139635a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b9a84ad19139635a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b9a84ad19139635a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b9a84ad19139635a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b9a84ad19139635a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b9a84ad19139635a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b9a84ad19139635a)]
    fn native_b9a84ad19139635a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b9a84ad19139635a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9a84ad19139635a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9A84AD19139635A,
        GROUP_NAME,
        "count_rust_s_s_0_9_b9a84ad19139635a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9a84ad19139635a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9a84ad19139635a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9a84ad19139635a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9a84ad19139635a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9a84ad19139635a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9a84ad19139635a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9a84ad19139635a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9a84ad19139635a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9a84ad19139635a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9a84ad19139635a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9a84ad19139635a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9a84ad19139635a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9a84ad19139635a)]
    fn rust_b9a84ad19139635a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9a84ad19139635a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9a84ad19139635a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9A84AD19139635A,
        GROUP_NAME,
        "count_rust_s_s_0_9_b9a84ad19139635a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9a84ad19139635a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9a84ad19139635a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9a84ad19139635a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9a84ad19139635a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9a84ad19139635a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9a84ad19139635a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9a84ad19139635a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9a84ad19139635a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9a84ad19139635a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9a84ad19139635a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9a84ad19139635a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9a84ad19139635a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9a84ad19139635a)]
    fn reference_b9a84ad19139635a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9a84ad19139635a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba5e998bf514791c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA5E998BF514791C,
        GROUP_NAME,
        "count_pcre_s_after_since_before_ba5e998bf514791c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba5e998bf514791c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba5e998bf514791c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba5e998bf514791c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba5e998bf514791c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba5e998bf514791c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba5e998bf514791c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba5e998bf514791c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba5e998bf514791c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba5e998bf514791c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba5e998bf514791c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba5e998bf514791c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba5e998bf514791c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba5e998bf514791c)]
    fn native_ba5e998bf514791c(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba5e998bf514791c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba5e998bf514791c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA5E998BF514791C,
        GROUP_NAME,
        "count_rust_s_after_since_before_ba5e998bf514791c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba5e998bf514791c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba5e998bf514791c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba5e998bf514791c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba5e998bf514791c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba5e998bf514791c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba5e998bf514791c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba5e998bf514791c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba5e998bf514791c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba5e998bf514791c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba5e998bf514791c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba5e998bf514791c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba5e998bf514791c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba5e998bf514791c)]
    fn rust_ba5e998bf514791c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba5e998bf514791c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba5e998bf514791c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA5E998BF514791C,
        GROUP_NAME,
        "count_rust_s_after_since_before_ba5e998bf514791c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba5e998bf514791c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba5e998bf514791c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba5e998bf514791c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba5e998bf514791c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba5e998bf514791c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba5e998bf514791c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba5e998bf514791c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba5e998bf514791c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba5e998bf514791c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba5e998bf514791c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba5e998bf514791c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba5e998bf514791c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba5e998bf514791c)]
    fn reference_ba5e998bf514791c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba5e998bf514791c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa9cfe659b5c1c29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA9CFE659B5C1C29,
        GROUP_NAME,
        "count_pcre_s_static_s_php_fa9cfe659b5c1c29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa9cfe659b5c1c29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa9cfe659b5c1c29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa9cfe659b5c1c29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa9cfe659b5c1c29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa9cfe659b5c1c29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa9cfe659b5c1c29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa9cfe659b5c1c29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa9cfe659b5c1c29)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa9cfe659b5c1c29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa9cfe659b5c1c29)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa9cfe659b5c1c29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa9cfe659b5c1c29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa9cfe659b5c1c29)]
    fn native_fa9cfe659b5c1c29(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa9cfe659b5c1c29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa9cfe659b5c1c29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA9CFE659B5C1C29,
        GROUP_NAME,
        "count_rust_s_static_s_php_fa9cfe659b5c1c29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa9cfe659b5c1c29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa9cfe659b5c1c29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa9cfe659b5c1c29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa9cfe659b5c1c29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa9cfe659b5c1c29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa9cfe659b5c1c29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa9cfe659b5c1c29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa9cfe659b5c1c29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa9cfe659b5c1c29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa9cfe659b5c1c29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa9cfe659b5c1c29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa9cfe659b5c1c29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa9cfe659b5c1c29)]
    fn rust_fa9cfe659b5c1c29(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa9cfe659b5c1c29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa9cfe659b5c1c29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA9CFE659B5C1C29,
        GROUP_NAME,
        "count_rust_s_static_s_php_fa9cfe659b5c1c29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa9cfe659b5c1c29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa9cfe659b5c1c29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa9cfe659b5c1c29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa9cfe659b5c1c29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa9cfe659b5c1c29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa9cfe659b5c1c29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa9cfe659b5c1c29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa9cfe659b5c1c29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa9cfe659b5c1c29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa9cfe659b5c1c29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa9cfe659b5c1c29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa9cfe659b5c1c29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa9cfe659b5c1c29)]
    fn reference_fa9cfe659b5c1c29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa9cfe659b5c1c29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be9668ac383686fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE9668AC383686FB,
        GROUP_NAME,
        "count_pcre_s_d_d_ee_be9668ac383686fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be9668ac383686fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be9668ac383686fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be9668ac383686fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be9668ac383686fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be9668ac383686fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be9668ac383686fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be9668ac383686fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be9668ac383686fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_be9668ac383686fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be9668ac383686fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_be9668ac383686fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be9668ac383686fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be9668ac383686fb)]
    fn native_be9668ac383686fb(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be9668ac383686fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be9668ac383686fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE9668AC383686FB,
        GROUP_NAME,
        "count_rust_s_d_d_ee_be9668ac383686fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be9668ac383686fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be9668ac383686fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be9668ac383686fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be9668ac383686fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be9668ac383686fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be9668ac383686fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be9668ac383686fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be9668ac383686fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be9668ac383686fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be9668ac383686fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be9668ac383686fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be9668ac383686fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be9668ac383686fb)]
    fn rust_be9668ac383686fb(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be9668ac383686fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be9668ac383686fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE9668AC383686FB,
        GROUP_NAME,
        "count_rust_s_d_d_ee_be9668ac383686fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be9668ac383686fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be9668ac383686fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be9668ac383686fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be9668ac383686fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be9668ac383686fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be9668ac383686fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be9668ac383686fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be9668ac383686fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be9668ac383686fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be9668ac383686fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be9668ac383686fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be9668ac383686fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be9668ac383686fb)]
    fn reference_be9668ac383686fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be9668ac383686fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2b763dc0165cb38f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2B763DC0165CB38F,
        GROUP_NAME,
        "count_pcre_s_d_1_3_2b763dc0165cb38f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2b763dc0165cb38f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2b763dc0165cb38f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2b763dc0165cb38f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2b763dc0165cb38f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2b763dc0165cb38f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2b763dc0165cb38f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2b763dc0165cb38f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2b763dc0165cb38f)]
    #[bench::space_run(args = (8usize), setup = setup_native_2b763dc0165cb38f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2b763dc0165cb38f)]
    #[bench::alternating(args = (10usize), setup = setup_native_2b763dc0165cb38f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2b763dc0165cb38f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2b763dc0165cb38f)]
    fn native_2b763dc0165cb38f(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2b763dc0165cb38f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b763dc0165cb38f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B763DC0165CB38F,
        GROUP_NAME,
        "count_rust_s_d_1_3_2b763dc0165cb38f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b763dc0165cb38f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b763dc0165cb38f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b763dc0165cb38f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b763dc0165cb38f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b763dc0165cb38f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b763dc0165cb38f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b763dc0165cb38f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b763dc0165cb38f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b763dc0165cb38f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b763dc0165cb38f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b763dc0165cb38f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b763dc0165cb38f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b763dc0165cb38f)]
    fn rust_2b763dc0165cb38f(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b763dc0165cb38f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b763dc0165cb38f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B763DC0165CB38F,
        GROUP_NAME,
        "count_rust_s_d_1_3_2b763dc0165cb38f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b763dc0165cb38f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b763dc0165cb38f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b763dc0165cb38f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b763dc0165cb38f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b763dc0165cb38f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b763dc0165cb38f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b763dc0165cb38f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b763dc0165cb38f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b763dc0165cb38f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b763dc0165cb38f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b763dc0165cb38f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b763dc0165cb38f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b763dc0165cb38f)]
    fn reference_2b763dc0165cb38f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b763dc0165cb38f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_039f02b63b358c34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_039F02B63B358C34,
        GROUP_NAME,
        "count_rust_a_xcodeproj_xcworkspace_z_039f02b63b358c34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_039f02b63b358c34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_039f02b63b358c34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_039f02b63b358c34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_039f02b63b358c34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_039f02b63b358c34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_039f02b63b358c34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_039f02b63b358c34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_039f02b63b358c34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_039f02b63b358c34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_039f02b63b358c34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_039f02b63b358c34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_039f02b63b358c34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_039f02b63b358c34)]
    fn rust_039f02b63b358c34(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_039f02b63b358c34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_039f02b63b358c34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_039F02B63B358C34,
        GROUP_NAME,
        "count_rust_a_xcodeproj_xcworkspace_z_039f02b63b358c34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_039f02b63b358c34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_039f02b63b358c34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_039f02b63b358c34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_039f02b63b358c34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_039f02b63b358c34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_039f02b63b358c34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_039f02b63b358c34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_039f02b63b358c34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_039f02b63b358c34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_039f02b63b358c34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_039f02b63b358c34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_039f02b63b358c34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_039f02b63b358c34)]
    fn reference_039f02b63b358c34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_039f02b63b358c34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a4e34c9f35ee417(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A4E34C9F35EE417,
        GROUP_NAME,
        "count_pcre_s_gem_s_logstash_4a4e34c9f35ee417"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a4e34c9f35ee417)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a4e34c9f35ee417)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a4e34c9f35ee417)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a4e34c9f35ee417)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a4e34c9f35ee417)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a4e34c9f35ee417)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a4e34c9f35ee417)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a4e34c9f35ee417)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a4e34c9f35ee417)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a4e34c9f35ee417)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a4e34c9f35ee417)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a4e34c9f35ee417)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a4e34c9f35ee417)]
    fn native_4a4e34c9f35ee417(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a4e34c9f35ee417"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a4e34c9f35ee417(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A4E34C9F35EE417,
        GROUP_NAME,
        "count_rust_s_gem_s_logstash_4a4e34c9f35ee417"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a4e34c9f35ee417)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a4e34c9f35ee417)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a4e34c9f35ee417)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a4e34c9f35ee417)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a4e34c9f35ee417)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a4e34c9f35ee417)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a4e34c9f35ee417)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a4e34c9f35ee417)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a4e34c9f35ee417)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a4e34c9f35ee417)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a4e34c9f35ee417)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a4e34c9f35ee417)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a4e34c9f35ee417)]
    fn rust_4a4e34c9f35ee417(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a4e34c9f35ee417"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a4e34c9f35ee417(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A4E34C9F35EE417,
        GROUP_NAME,
        "count_rust_s_gem_s_logstash_4a4e34c9f35ee417"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a4e34c9f35ee417)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a4e34c9f35ee417)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a4e34c9f35ee417)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a4e34c9f35ee417)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a4e34c9f35ee417)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a4e34c9f35ee417)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a4e34c9f35ee417)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a4e34c9f35ee417)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a4e34c9f35ee417)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a4e34c9f35ee417)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a4e34c9f35ee417)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a4e34c9f35ee417)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a4e34c9f35ee417)]
    fn reference_4a4e34c9f35ee417(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a4e34c9f35ee417"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eab7a469ddbfa732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EAB7A469DDBFA732,
        GROUP_NAME,
        "count_pcre_s_gem_s_logstash_eab7a469ddbfa732"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eab7a469ddbfa732)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eab7a469ddbfa732)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eab7a469ddbfa732)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eab7a469ddbfa732)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eab7a469ddbfa732)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eab7a469ddbfa732)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eab7a469ddbfa732)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eab7a469ddbfa732)]
    #[bench::space_run(args = (8usize), setup = setup_native_eab7a469ddbfa732)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eab7a469ddbfa732)]
    #[bench::alternating(args = (10usize), setup = setup_native_eab7a469ddbfa732)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eab7a469ddbfa732)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eab7a469ddbfa732)]
    fn native_eab7a469ddbfa732(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eab7a469ddbfa732"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eab7a469ddbfa732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAB7A469DDBFA732,
        GROUP_NAME,
        "count_rust_s_gem_s_logstash_eab7a469ddbfa732"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eab7a469ddbfa732)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eab7a469ddbfa732)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eab7a469ddbfa732)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eab7a469ddbfa732)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eab7a469ddbfa732)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eab7a469ddbfa732)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eab7a469ddbfa732)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eab7a469ddbfa732)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eab7a469ddbfa732)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eab7a469ddbfa732)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eab7a469ddbfa732)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eab7a469ddbfa732)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eab7a469ddbfa732)]
    fn rust_eab7a469ddbfa732(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eab7a469ddbfa732"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eab7a469ddbfa732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAB7A469DDBFA732,
        GROUP_NAME,
        "count_rust_s_gem_s_logstash_eab7a469ddbfa732"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eab7a469ddbfa732)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eab7a469ddbfa732)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eab7a469ddbfa732)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eab7a469ddbfa732)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eab7a469ddbfa732)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eab7a469ddbfa732)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eab7a469ddbfa732)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eab7a469ddbfa732)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eab7a469ddbfa732)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eab7a469ddbfa732)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eab7a469ddbfa732)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eab7a469ddbfa732)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eab7a469ddbfa732)]
    fn reference_eab7a469ddbfa732(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eab7a469ddbfa732"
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
                criterion::BenchmarkId::new(NATIVE_32FF5F51ACAA8C9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32ff5f51acaa8c9f(regime);
                    bencher.iter(|| native_32ff5f51acaa8c9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32FF5F51ACAA8C9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32ff5f51acaa8c9f(regime);
                    bencher.iter(|| rust_32ff5f51acaa8c9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32FF5F51ACAA8C9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32ff5f51acaa8c9f(regime);
                    bencher.iter(|| reference_32ff5f51acaa8c9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F54E57965F9E6C9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f54e57965f9e6c9c(regime);
                    bencher.iter(|| native_f54e57965f9e6c9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F54E57965F9E6C9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f54e57965f9e6c9c(regime);
                    bencher.iter(|| rust_f54e57965f9e6c9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F54E57965F9E6C9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f54e57965f9e6c9c(regime);
                    bencher.iter(|| reference_f54e57965f9e6c9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29872DEC4EBCFAD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29872dec4ebcfad0(regime);
                    bencher.iter(|| native_29872dec4ebcfad0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29872DEC4EBCFAD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29872dec4ebcfad0(regime);
                    bencher.iter(|| rust_29872dec4ebcfad0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29872DEC4EBCFAD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29872dec4ebcfad0(regime);
                    bencher.iter(|| reference_29872dec4ebcfad0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0E07CC004871A65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0e07cc004871a65(regime);
                    bencher.iter(|| native_f0e07cc004871a65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0E07CC004871A65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0e07cc004871a65(regime);
                    bencher.iter(|| rust_f0e07cc004871a65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0E07CC004871A65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0e07cc004871a65(regime);
                    bencher.iter(|| reference_f0e07cc004871a65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3991EA1D13836617.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3991ea1d13836617(regime);
                    bencher.iter(|| native_3991ea1d13836617(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3991EA1D13836617.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3991ea1d13836617(regime);
                    bencher.iter(|| rust_3991ea1d13836617(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3991EA1D13836617.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3991ea1d13836617(regime);
                    bencher.iter(|| reference_3991ea1d13836617(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_88111B93E88082C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_88111b93e88082c0(regime);
                    bencher.iter(|| native_88111b93e88082c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88111B93E88082C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88111b93e88082c0(regime);
                    bencher.iter(|| rust_88111b93e88082c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88111B93E88082C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88111b93e88082c0(regime);
                    bencher.iter(|| reference_88111b93e88082c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F35CC76BCBB6A11A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f35cc76bcbb6a11a(regime);
                    bencher.iter(|| native_f35cc76bcbb6a11a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F35CC76BCBB6A11A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f35cc76bcbb6a11a(regime);
                    bencher.iter(|| rust_f35cc76bcbb6a11a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F35CC76BCBB6A11A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f35cc76bcbb6a11a(regime);
                    bencher.iter(|| reference_f35cc76bcbb6a11a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5D0BA185CEB8D4D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5d0ba185ceb8d4d7(regime);
                    bencher.iter(|| native_5d0ba185ceb8d4d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D0BA185CEB8D4D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d0ba185ceb8d4d7(regime);
                    bencher.iter(|| rust_5d0ba185ceb8d4d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D0BA185CEB8D4D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d0ba185ceb8d4d7(regime);
                    bencher.iter(|| reference_5d0ba185ceb8d4d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1775AA27367C9A62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1775aa27367c9a62(regime);
                    bencher.iter(|| native_1775aa27367c9a62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1775AA27367C9A62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1775aa27367c9a62(regime);
                    bencher.iter(|| rust_1775aa27367c9a62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1775AA27367C9A62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1775aa27367c9a62(regime);
                    bencher.iter(|| reference_1775aa27367c9a62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5598E9D66E7F60F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5598e9d66e7f60f(regime);
                    bencher.iter(|| native_b5598e9d66e7f60f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5598E9D66E7F60F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5598e9d66e7f60f(regime);
                    bencher.iter(|| rust_b5598e9d66e7f60f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5598E9D66E7F60F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5598e9d66e7f60f(regime);
                    bencher.iter(|| reference_b5598e9d66e7f60f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62D8086336BEA776.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62d8086336bea776(regime);
                    bencher.iter(|| native_62d8086336bea776(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62D8086336BEA776.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62d8086336bea776(regime);
                    bencher.iter(|| rust_62d8086336bea776(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62D8086336BEA776.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62d8086336bea776(regime);
                    bencher.iter(|| reference_62d8086336bea776(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B7AD90372779205A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b7ad90372779205a(regime);
                    bencher.iter(|| native_b7ad90372779205a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7AD90372779205A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7ad90372779205a(regime);
                    bencher.iter(|| rust_b7ad90372779205a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7AD90372779205A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7ad90372779205a(regime);
                    bencher.iter(|| reference_b7ad90372779205a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CEA94DFBDE9CE326.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cea94dfbde9ce326(regime);
                    bencher.iter(|| native_cea94dfbde9ce326(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEA94DFBDE9CE326.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cea94dfbde9ce326(regime);
                    bencher.iter(|| rust_cea94dfbde9ce326(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEA94DFBDE9CE326.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cea94dfbde9ce326(regime);
                    bencher.iter(|| reference_cea94dfbde9ce326(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59BDAA4CC6EA5085.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59bdaa4cc6ea5085(regime);
                    bencher.iter(|| native_59bdaa4cc6ea5085(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59BDAA4CC6EA5085.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59bdaa4cc6ea5085(regime);
                    bencher.iter(|| rust_59bdaa4cc6ea5085(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59BDAA4CC6EA5085.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59bdaa4cc6ea5085(regime);
                    bencher.iter(|| reference_59bdaa4cc6ea5085(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBDA2CC3A5418814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbda2cc3a5418814(regime);
                    bencher.iter(|| native_fbda2cc3a5418814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBDA2CC3A5418814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbda2cc3a5418814(regime);
                    bencher.iter(|| rust_fbda2cc3a5418814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBDA2CC3A5418814.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbda2cc3a5418814(regime);
                    bencher.iter(|| reference_fbda2cc3a5418814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E4AD57E24428829.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e4ad57e24428829(regime);
                    bencher.iter(|| native_0e4ad57e24428829(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E4AD57E24428829.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e4ad57e24428829(regime);
                    bencher.iter(|| rust_0e4ad57e24428829(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E4AD57E24428829.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e4ad57e24428829(regime);
                    bencher.iter(|| reference_0e4ad57e24428829(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC4BA00BC50D80B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc4ba00bc50d80b3(regime);
                    bencher.iter(|| native_cc4ba00bc50d80b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC4BA00BC50D80B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc4ba00bc50d80b3(regime);
                    bencher.iter(|| rust_cc4ba00bc50d80b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC4BA00BC50D80B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc4ba00bc50d80b3(regime);
                    bencher.iter(|| reference_cc4ba00bc50d80b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF8EB8F795721D54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df8eb8f795721d54(regime);
                    bencher.iter(|| native_df8eb8f795721d54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF8EB8F795721D54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df8eb8f795721d54(regime);
                    bencher.iter(|| rust_df8eb8f795721d54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF8EB8F795721D54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df8eb8f795721d54(regime);
                    bencher.iter(|| reference_df8eb8f795721d54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E093A479EC9DF354.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e093a479ec9df354(regime);
                    bencher.iter(|| native_e093a479ec9df354(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E093A479EC9DF354.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e093a479ec9df354(regime);
                    bencher.iter(|| rust_e093a479ec9df354(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E093A479EC9DF354.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e093a479ec9df354(regime);
                    bencher.iter(|| reference_e093a479ec9df354(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C760504F22BEED9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c760504f22beed9(regime);
                    bencher.iter(|| native_4c760504f22beed9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C760504F22BEED9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c760504f22beed9(regime);
                    bencher.iter(|| rust_4c760504f22beed9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C760504F22BEED9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c760504f22beed9(regime);
                    bencher.iter(|| reference_4c760504f22beed9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A36305455E815BA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a36305455e815ba4(regime);
                    bencher.iter(|| native_a36305455e815ba4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A36305455E815BA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a36305455e815ba4(regime);
                    bencher.iter(|| rust_a36305455e815ba4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A36305455E815BA4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a36305455e815ba4(regime);
                    bencher.iter(|| reference_a36305455e815ba4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF011F1389DF1599.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af011f1389df1599(regime);
                    bencher.iter(|| native_af011f1389df1599(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF011F1389DF1599.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af011f1389df1599(regime);
                    bencher.iter(|| rust_af011f1389df1599(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF011F1389DF1599.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af011f1389df1599(regime);
                    bencher.iter(|| reference_af011f1389df1599(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A0E450F70A8E01B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a0e450f70a8e01b8(regime);
                    bencher.iter(|| native_a0e450f70a8e01b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0E450F70A8E01B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0e450f70a8e01b8(regime);
                    bencher.iter(|| rust_a0e450f70a8e01b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0E450F70A8E01B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0e450f70a8e01b8(regime);
                    bencher.iter(|| reference_a0e450f70a8e01b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_343ACABC5D19A5DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_343acabc5d19a5de(regime);
                    bencher.iter(|| native_343acabc5d19a5de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_343ACABC5D19A5DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_343acabc5d19a5de(regime);
                    bencher.iter(|| rust_343acabc5d19a5de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_343ACABC5D19A5DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_343acabc5d19a5de(regime);
                    bencher.iter(|| reference_343acabc5d19a5de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B9A84AD19139635A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b9a84ad19139635a(regime);
                    bencher.iter(|| native_b9a84ad19139635a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9A84AD19139635A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9a84ad19139635a(regime);
                    bencher.iter(|| rust_b9a84ad19139635a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9A84AD19139635A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9a84ad19139635a(regime);
                    bencher.iter(|| reference_b9a84ad19139635a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA5E998BF514791C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba5e998bf514791c(regime);
                    bencher.iter(|| native_ba5e998bf514791c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA5E998BF514791C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba5e998bf514791c(regime);
                    bencher.iter(|| rust_ba5e998bf514791c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA5E998BF514791C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba5e998bf514791c(regime);
                    bencher.iter(|| reference_ba5e998bf514791c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA9CFE659B5C1C29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa9cfe659b5c1c29(regime);
                    bencher.iter(|| native_fa9cfe659b5c1c29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA9CFE659B5C1C29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa9cfe659b5c1c29(regime);
                    bencher.iter(|| rust_fa9cfe659b5c1c29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA9CFE659B5C1C29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa9cfe659b5c1c29(regime);
                    bencher.iter(|| reference_fa9cfe659b5c1c29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE9668AC383686FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be9668ac383686fb(regime);
                    bencher.iter(|| native_be9668ac383686fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE9668AC383686FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be9668ac383686fb(regime);
                    bencher.iter(|| rust_be9668ac383686fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE9668AC383686FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be9668ac383686fb(regime);
                    bencher.iter(|| reference_be9668ac383686fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2B763DC0165CB38F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2b763dc0165cb38f(regime);
                    bencher.iter(|| native_2b763dc0165cb38f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B763DC0165CB38F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b763dc0165cb38f(regime);
                    bencher.iter(|| rust_2b763dc0165cb38f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B763DC0165CB38F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b763dc0165cb38f(regime);
                    bencher.iter(|| reference_2b763dc0165cb38f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_039F02B63B358C34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_039f02b63b358c34(regime);
                    bencher.iter(|| rust_039f02b63b358c34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_039F02B63B358C34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_039f02b63b358c34(regime);
                    bencher.iter(|| reference_039f02b63b358c34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A4E34C9F35EE417.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a4e34c9f35ee417(regime);
                    bencher.iter(|| native_4a4e34c9f35ee417(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A4E34C9F35EE417.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a4e34c9f35ee417(regime);
                    bencher.iter(|| rust_4a4e34c9f35ee417(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A4E34C9F35EE417.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a4e34c9f35ee417(regime);
                    bencher.iter(|| reference_4a4e34c9f35ee417(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EAB7A469DDBFA732.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eab7a469ddbfa732(regime);
                    bencher.iter(|| native_eab7a469ddbfa732(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAB7A469DDBFA732.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eab7a469ddbfa732(regime);
                    bencher.iter(|| rust_eab7a469ddbfa732(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAB7A469DDBFA732.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eab7a469ddbfa732(regime);
                    bencher.iter(|| reference_eab7a469ddbfa732(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_32FF5F51ACAA8C9F , RUST_32FF5F51ACAA8C9F , REFERENCE_32FF5F51ACAA8C9F , NATIVE_F54E57965F9E6C9C , RUST_F54E57965F9E6C9C , REFERENCE_F54E57965F9E6C9C , NATIVE_29872DEC4EBCFAD0 , RUST_29872DEC4EBCFAD0 , REFERENCE_29872DEC4EBCFAD0 , NATIVE_F0E07CC004871A65 , RUST_F0E07CC004871A65 , REFERENCE_F0E07CC004871A65 , NATIVE_3991EA1D13836617 , RUST_3991EA1D13836617 , REFERENCE_3991EA1D13836617 , NATIVE_88111B93E88082C0 , RUST_88111B93E88082C0 , REFERENCE_88111B93E88082C0 , NATIVE_F35CC76BCBB6A11A , RUST_F35CC76BCBB6A11A , REFERENCE_F35CC76BCBB6A11A , NATIVE_5D0BA185CEB8D4D7 , RUST_5D0BA185CEB8D4D7 , REFERENCE_5D0BA185CEB8D4D7 , NATIVE_1775AA27367C9A62 , RUST_1775AA27367C9A62 , REFERENCE_1775AA27367C9A62 , NATIVE_B5598E9D66E7F60F , RUST_B5598E9D66E7F60F , REFERENCE_B5598E9D66E7F60F , NATIVE_62D8086336BEA776 , RUST_62D8086336BEA776 , REFERENCE_62D8086336BEA776 , NATIVE_B7AD90372779205A , RUST_B7AD90372779205A , REFERENCE_B7AD90372779205A , NATIVE_CEA94DFBDE9CE326 , RUST_CEA94DFBDE9CE326 , REFERENCE_CEA94DFBDE9CE326 , NATIVE_59BDAA4CC6EA5085 , RUST_59BDAA4CC6EA5085 , REFERENCE_59BDAA4CC6EA5085 , NATIVE_FBDA2CC3A5418814 , RUST_FBDA2CC3A5418814 , REFERENCE_FBDA2CC3A5418814 , NATIVE_0E4AD57E24428829 , RUST_0E4AD57E24428829 , REFERENCE_0E4AD57E24428829 , NATIVE_CC4BA00BC50D80B3 , RUST_CC4BA00BC50D80B3 , REFERENCE_CC4BA00BC50D80B3 , NATIVE_DF8EB8F795721D54 , RUST_DF8EB8F795721D54 , REFERENCE_DF8EB8F795721D54 , NATIVE_E093A479EC9DF354 , RUST_E093A479EC9DF354 , REFERENCE_E093A479EC9DF354 , NATIVE_4C760504F22BEED9 , RUST_4C760504F22BEED9 , REFERENCE_4C760504F22BEED9 , NATIVE_A36305455E815BA4 , RUST_A36305455E815BA4 , REFERENCE_A36305455E815BA4 , NATIVE_AF011F1389DF1599 , RUST_AF011F1389DF1599 , REFERENCE_AF011F1389DF1599 , NATIVE_A0E450F70A8E01B8 , RUST_A0E450F70A8E01B8 , REFERENCE_A0E450F70A8E01B8 , NATIVE_343ACABC5D19A5DE , RUST_343ACABC5D19A5DE , REFERENCE_343ACABC5D19A5DE , NATIVE_B9A84AD19139635A , RUST_B9A84AD19139635A , REFERENCE_B9A84AD19139635A , NATIVE_BA5E998BF514791C , RUST_BA5E998BF514791C , REFERENCE_BA5E998BF514791C , NATIVE_FA9CFE659B5C1C29 , RUST_FA9CFE659B5C1C29 , REFERENCE_FA9CFE659B5C1C29 , NATIVE_BE9668AC383686FB , RUST_BE9668AC383686FB , REFERENCE_BE9668AC383686FB , NATIVE_2B763DC0165CB38F , RUST_2B763DC0165CB38F , REFERENCE_2B763DC0165CB38F , RUST_039F02B63B358C34 , REFERENCE_039F02B63B358C34 , NATIVE_4A4E34C9F35EE417 , RUST_4A4E34C9F35EE417 , REFERENCE_4A4E34C9F35EE417 , NATIVE_EAB7A469DDBFA732 , RUST_EAB7A469DDBFA732 , REFERENCE_EAB7A469DDBFA732] , } , } ,);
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
