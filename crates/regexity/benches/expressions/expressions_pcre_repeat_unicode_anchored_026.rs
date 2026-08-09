//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_026";
regexity::regex!(Native0, ".+?-([0-9]+)$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, ".+?-([0-9]+)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\s+([!?]\\s*)\\z", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\s+([!?]\\s*)\\z", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[^[:alnum:]]+$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[^[:alnum:]]+$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    ".+ (?<user>.+):(?<role>.+):(?<type>.+):(?<level>.+)$",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    ".+ (?<user>.+):(?<role>.+):(?<type>.+):(?<level>.+)$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\s+LIMIT\\s+\\d+;?$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\s+LIMIT\\s+\\d+;?$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[A-Za-z]{1020}.{4}$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[A-Za-z]{1020}.{4}$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "[0-9a-f]{2}/[0-9a-f]{2}/[0-9a-f]{64}/\\d\\d\\d\\d_\\d\\d_\\d\\d/\\d+/\\d+/.+$",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "[0-9a-f]{2}/[0-9a-f]{2}/[0-9a-f]{64}/\\d\\d\\d\\d_\\d\\d_\\d\\d/\\d+/\\d+/.+$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\d{4}-\\d{2}-\\d{2}$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\d{4}-\\d{2}-\\d{2}$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}$",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, ".*^(HTTP\\/\\d(?:\\.\\d)?)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, ".*^(HTTP\\/\\d(?:\\.\\d)?)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\s*\\([wW]as:[^\\)]+\\)\\s*$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\s*\\([wW]as:[^\\)]+\\)\\s*$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\s*\\(#\\d+\\)$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\s*\\(#\\d+\\)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\s*\\(.+\\)\\s*$", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\s*\\(.+\\)\\s*$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\n*=cut\\b[^\\n]*\\n+", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\n*=cut\\b[^\\n]*\\n+", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\n*=pod\\b[^\\n]*\\n+", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\n*=pod\\b[^\\n]*\\n+", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[+-]?\\d+(b|B|L|l|s|S)?\\b", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[+-]?\\d+(b|B|L|l|s|S)?\\b", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "[^@a-zA-Z0-9_]?`?([@a-zA-Z_][@a-zA-Z0-9_]*`?\\.`?[a-zA-Z0-9_`]+)`?\\b",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "[^@a-zA-Z0-9_]?`?([@a-zA-Z_][@a-zA-Z0-9_]*`?\\.`?[a-zA-Z0-9_`]+)`?\\b",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(?:\\()?Brave(?:\\))?\\s*$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(?:\\()?Brave(?:\\))?\\s*$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "DROP TABLE (.+?)$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "DROP TABLE (.+?)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "Lint at line ([0-9]+).*:(.*)$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "Lint at line ([0-9]+).*:(.*)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "/tarball/([^/]+)$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "/tarball/([^/]+)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "Migration(\\d+).*?\\.php$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "Migration(\\d+).*?\\.php$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "extensions/([\\w-]+)[\\\\/]?$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "extensions/([\\w-]+)[\\\\/]?$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "apps/([\\w-]+)[\\\\/]?$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "apps/([\\w-]+)[\\\\/]?$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "skins/(\\w+)/?$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "skins/(\\w+)/?$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "META-INF/maven/(.+)/(.+)/pom\\.properties$",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "META-INF/maven/(.+)/(.+)/pom\\.properties$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "/archive/refs/tags/([^/]+)\\.tar\\.gz$",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "/archive/refs/tags/([^/]+)\\.tar\\.gz$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "::(\\w+)Action$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "::(\\w+)Action$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "/archive/refs/tags/([^/]+)\\.zip$",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "/archive/refs/tags/([^/]+)\\.zip$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "/archive/([^/]+)\\.zip$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "/archive/([^/]+)\\.zip$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "/([^/]+)Result$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "/([^/]+)Result$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "/archive/([^/]+)\\.tar\\.gz$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "/archive/([^/]+)\\.tar\\.gz$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3538usize,
        id: "ab55f1a76f150d2e",
        pattern: ".+?-([0-9]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/widgets.php",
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
        index: 8299usize,
        id: "376771fa30e7ea0d",
        pattern: "\\s+([!?]\\s*)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/text_cleaner.rb",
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
        index: 5959usize,
        id: "1e31ddedb219b7eb",
        pattern: "[^[:alnum:]]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_sendmail.php",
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
        index: 3524usize,
        id: "cef9d7e78703e9d1",
        pattern: ".+ (?<user>.+):(?<role>.+):(?<type>.+):(?<level>.+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/resource/selinux_fcontext.rb",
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
        index: 8312usize,
        id: "3aee4c5d4d68b753",
        pattern: "\\s+LIMIT\\s+\\d+;?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/models/user_query.rb",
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
        index: 5596usize,
        id: "3ba54f8b3ace62c8",
        pattern: "[A-Za-z]{1020}.{4}$",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_gcti_cobaltstrike.yar",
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
        index: 5511usize,
        id: "afe4dd6eecc2fd16",
        pattern: "[0-9a-f]{2}/[0-9a-f]{2}/[0-9a-f]{64}/\\d\\d\\d\\d_\\d\\d_\\d\\d/\\d+/\\d+/.+$",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/cleanup/remote_artifacts.rb",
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
        index: 8054usize,
        id: "287737dedb0bda8f",
        pattern: "\\d{4}-\\d{2}-\\d{2}$",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/resource/inspec_waiver.rb",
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
        index: 8048usize,
        id: "dc2beafe5542ad71",
        pattern: "\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}$",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/http/url.rb",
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
        index: 3505usize,
        id: "4d76b56f74f09354",
        pattern: ".*^(HTTP\\/\\d(?:\\.\\d)?)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tinyish/Base.pm",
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
        index: 8252usize,
        id: "29246bc8561c3f8c",
        pattern: "\\s*\\([wW]as:[^\\)]+\\)\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 8248usize,
        id: "ea4996854376f9e9",
        pattern: "\\s*\\(#\\d+\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/changelog-generator/run.php",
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
        index: 8250usize,
        id: "e036958030f3d751",
        pattern: "\\s*\\(.+\\)\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-mail.php",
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
        index: 8065usize,
        id: "95f6ef97cf438a47",
        pattern: "\\n*=cut\\b[^\\n]*\\n+",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install.pm",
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
        index: 8066usize,
        id: "fab59e49c9555c3a",
        pattern: "\\n*=pod\\b[^\\n]*\\n+",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install.pm",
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
        index: 5410usize,
        id: "a36dab5f4fb9947d",
        pattern: "[+-]?\\d+(b|B|L|l|s|S)?\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/MinecraftCommands/syntax-mcfunction/blob/cb179b5cad5d5add8557f32bc77f2a714f409879/mcfunction.tmLanguage.json",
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
        index: 5929usize,
        id: "d1a6f0ba77ccb6ae",
        pattern: "[^@a-zA-Z0-9_]?`?([@a-zA-Z_][@a-zA-Z0-9_]*`?\\.`?[a-zA-Z0-9_`]+)`?\\b",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Segment/SegmentExpression.php",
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
        index: 957usize,
        id: "137f9156e54e825d",
        pattern: "(?:\\()?Brave(?:\\))?\\s*$",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4798usize,
        id: "a6747aef817b4dc9",
        pattern: "DROP TABLE (.+?)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/PrestaShopBundle/Command/UpdateSchemaCommand.php",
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
        index: 4937usize,
        id: "91a819d3909c03d4",
        pattern: "Lint at line ([0-9]+).*:(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Squiz/Sniffs/Debug/JSLintSniff.php",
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
        index: 3665usize,
        id: "c7cd39c375cc2e02",
        pattern: "/tarball/([^/]+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 4981usize,
        id: "03ac193136cd36c0",
        pattern: "Migration(\\d+).*?\\.php$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/Migration/Command/RefreshMigrationCommand.php",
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
        index: 13263usize,
        id: "a74a02ffd321963c",
        pattern: "extensions/([\\w-]+)[\\\\/]?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/build/controllers/PhpDocController.php",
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
        index: 13075usize,
        id: "e009b0103506f75a",
        pattern: "apps/([\\w-]+)[\\\\/]?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/build/controllers/PhpDocController.php",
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
        index: 13744usize,
        id: "e1cbc8a78347dab7",
        pattern: "skins/(\\w+)/?$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_install.php",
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
        index: 4950usize,
        id: "b5e502c1b6f81b84",
        pattern: "META-INF/maven/(.+)/(.+)/pom\\.properties$",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/.buildkite/scripts/snyk/artifact-scan/extract_versions.rb",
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
        index: 3623usize,
        id: "15338609c7d37935",
        pattern: "/archive/refs/tags/([^/]+)\\.tar\\.gz$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 3725usize,
        id: "188d58525ca803f8",
        pattern: "::(\\w+)Action$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Core/Search/ControllerAction.php",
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
        index: 3624usize,
        id: "223c606f0eea6eac",
        pattern: "/archive/refs/tags/([^/]+)\\.zip$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 3622usize,
        id: "55625f321a0e9265",
        pattern: "/archive/([^/]+)\\.zip$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 3575usize,
        id: "750bf0376932336e",
        pattern: "/([^/]+)Result$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/Api/ApiDefinition/Generator/StoreApiGenerator.php",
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
        index: 3621usize,
        id: "820fac55c4a4e2f4",
        pattern: "/archive/([^/]+)\\.tar\\.gz$",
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
    fn setup_native_ab55f1a76f150d2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_AB55F1A76F150D2E, GROUP_NAME, "count_pcre_0_9_ab55f1a76f150d2e")]
    #[bench::empty(args = (0usize), setup = setup_native_ab55f1a76f150d2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ab55f1a76f150d2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ab55f1a76f150d2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ab55f1a76f150d2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ab55f1a76f150d2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ab55f1a76f150d2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ab55f1a76f150d2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ab55f1a76f150d2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_ab55f1a76f150d2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ab55f1a76f150d2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_ab55f1a76f150d2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ab55f1a76f150d2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ab55f1a76f150d2e)]
    fn native_ab55f1a76f150d2e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ab55f1a76f150d2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab55f1a76f150d2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AB55F1A76F150D2E, GROUP_NAME, "count_rust_0_9_ab55f1a76f150d2e")]
    #[bench::empty(args = (0usize), setup = setup_rust_ab55f1a76f150d2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab55f1a76f150d2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab55f1a76f150d2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab55f1a76f150d2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab55f1a76f150d2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab55f1a76f150d2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab55f1a76f150d2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab55f1a76f150d2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab55f1a76f150d2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab55f1a76f150d2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab55f1a76f150d2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab55f1a76f150d2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab55f1a76f150d2e)]
    fn rust_ab55f1a76f150d2e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab55f1a76f150d2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab55f1a76f150d2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB55F1A76F150D2E,
        GROUP_NAME,
        "count_rust_0_9_ab55f1a76f150d2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab55f1a76f150d2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab55f1a76f150d2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab55f1a76f150d2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab55f1a76f150d2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab55f1a76f150d2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab55f1a76f150d2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab55f1a76f150d2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab55f1a76f150d2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab55f1a76f150d2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab55f1a76f150d2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab55f1a76f150d2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab55f1a76f150d2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab55f1a76f150d2e)]
    fn reference_ab55f1a76f150d2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab55f1a76f150d2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_376771fa30e7ea0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_376771FA30E7EA0D, GROUP_NAME, "count_rust_s_s_z_376771fa30e7ea0d")]
    #[bench::empty(args = (0usize), setup = setup_rust_376771fa30e7ea0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_376771fa30e7ea0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_376771fa30e7ea0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_376771fa30e7ea0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_376771fa30e7ea0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_376771fa30e7ea0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_376771fa30e7ea0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_376771fa30e7ea0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_376771fa30e7ea0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_376771fa30e7ea0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_376771fa30e7ea0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_376771fa30e7ea0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_376771fa30e7ea0d)]
    fn rust_376771fa30e7ea0d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_376771fa30e7ea0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_376771fa30e7ea0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_376771FA30E7EA0D,
        GROUP_NAME,
        "count_rust_s_s_z_376771fa30e7ea0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_376771fa30e7ea0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_376771fa30e7ea0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_376771fa30e7ea0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_376771fa30e7ea0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_376771fa30e7ea0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_376771fa30e7ea0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_376771fa30e7ea0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_376771fa30e7ea0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_376771fa30e7ea0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_376771fa30e7ea0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_376771fa30e7ea0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_376771fa30e7ea0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_376771fa30e7ea0d)]
    fn reference_376771fa30e7ea0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_376771fa30e7ea0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e31ddedb219b7eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E31DDEDB219B7EB,
        GROUP_NAME,
        "count_pcre_alnum_1e31ddedb219b7eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e31ddedb219b7eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e31ddedb219b7eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e31ddedb219b7eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e31ddedb219b7eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e31ddedb219b7eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e31ddedb219b7eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e31ddedb219b7eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e31ddedb219b7eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e31ddedb219b7eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e31ddedb219b7eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e31ddedb219b7eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e31ddedb219b7eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e31ddedb219b7eb)]
    fn native_1e31ddedb219b7eb(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e31ddedb219b7eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e31ddedb219b7eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1E31DDEDB219B7EB, GROUP_NAME, "count_rust_alnum_1e31ddedb219b7eb")]
    #[bench::empty(args = (0usize), setup = setup_rust_1e31ddedb219b7eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e31ddedb219b7eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e31ddedb219b7eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e31ddedb219b7eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e31ddedb219b7eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e31ddedb219b7eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e31ddedb219b7eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e31ddedb219b7eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e31ddedb219b7eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e31ddedb219b7eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e31ddedb219b7eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e31ddedb219b7eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e31ddedb219b7eb)]
    fn rust_1e31ddedb219b7eb(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e31ddedb219b7eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e31ddedb219b7eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E31DDEDB219B7EB,
        GROUP_NAME,
        "count_rust_alnum_1e31ddedb219b7eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e31ddedb219b7eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e31ddedb219b7eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e31ddedb219b7eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e31ddedb219b7eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e31ddedb219b7eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e31ddedb219b7eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e31ddedb219b7eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e31ddedb219b7eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e31ddedb219b7eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e31ddedb219b7eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e31ddedb219b7eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e31ddedb219b7eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e31ddedb219b7eb)]
    fn reference_1e31ddedb219b7eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e31ddedb219b7eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cef9d7e78703e9d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CEF9D7E78703E9D1,
        GROUP_NAME,
        "count_pcre_user_role_type_level_cef9d7e78703e9d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cef9d7e78703e9d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cef9d7e78703e9d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cef9d7e78703e9d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cef9d7e78703e9d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cef9d7e78703e9d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cef9d7e78703e9d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cef9d7e78703e9d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cef9d7e78703e9d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_cef9d7e78703e9d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cef9d7e78703e9d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_cef9d7e78703e9d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cef9d7e78703e9d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cef9d7e78703e9d1)]
    fn native_cef9d7e78703e9d1(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cef9d7e78703e9d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cef9d7e78703e9d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEF9D7E78703E9D1,
        GROUP_NAME,
        "count_rust_user_role_type_level_cef9d7e78703e9d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cef9d7e78703e9d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cef9d7e78703e9d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cef9d7e78703e9d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cef9d7e78703e9d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cef9d7e78703e9d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cef9d7e78703e9d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cef9d7e78703e9d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cef9d7e78703e9d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cef9d7e78703e9d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cef9d7e78703e9d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cef9d7e78703e9d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cef9d7e78703e9d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cef9d7e78703e9d1)]
    fn rust_cef9d7e78703e9d1(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cef9d7e78703e9d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cef9d7e78703e9d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEF9D7E78703E9D1,
        GROUP_NAME,
        "count_rust_user_role_type_level_cef9d7e78703e9d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cef9d7e78703e9d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cef9d7e78703e9d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cef9d7e78703e9d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cef9d7e78703e9d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cef9d7e78703e9d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cef9d7e78703e9d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cef9d7e78703e9d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cef9d7e78703e9d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cef9d7e78703e9d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cef9d7e78703e9d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cef9d7e78703e9d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cef9d7e78703e9d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cef9d7e78703e9d1)]
    fn reference_cef9d7e78703e9d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cef9d7e78703e9d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3aee4c5d4d68b753(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3AEE4C5D4D68B753,
        GROUP_NAME,
        "count_pcre_s_limit_s_d_3aee4c5d4d68b753"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3aee4c5d4d68b753)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3aee4c5d4d68b753)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3aee4c5d4d68b753)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3aee4c5d4d68b753)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3aee4c5d4d68b753)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3aee4c5d4d68b753)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3aee4c5d4d68b753)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3aee4c5d4d68b753)]
    #[bench::space_run(args = (8usize), setup = setup_native_3aee4c5d4d68b753)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3aee4c5d4d68b753)]
    #[bench::alternating(args = (10usize), setup = setup_native_3aee4c5d4d68b753)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3aee4c5d4d68b753)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3aee4c5d4d68b753)]
    fn native_3aee4c5d4d68b753(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3aee4c5d4d68b753"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3aee4c5d4d68b753(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3AEE4C5D4D68B753,
        GROUP_NAME,
        "count_rust_s_limit_s_d_3aee4c5d4d68b753"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3aee4c5d4d68b753)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3aee4c5d4d68b753)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3aee4c5d4d68b753)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3aee4c5d4d68b753)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3aee4c5d4d68b753)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3aee4c5d4d68b753)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3aee4c5d4d68b753)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3aee4c5d4d68b753)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3aee4c5d4d68b753)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3aee4c5d4d68b753)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3aee4c5d4d68b753)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3aee4c5d4d68b753)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3aee4c5d4d68b753)]
    fn rust_3aee4c5d4d68b753(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3aee4c5d4d68b753"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3aee4c5d4d68b753(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AEE4C5D4D68B753,
        GROUP_NAME,
        "count_rust_s_limit_s_d_3aee4c5d4d68b753"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3aee4c5d4d68b753)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3aee4c5d4d68b753)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3aee4c5d4d68b753)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3aee4c5d4d68b753)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3aee4c5d4d68b753)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3aee4c5d4d68b753)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3aee4c5d4d68b753)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3aee4c5d4d68b753)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3aee4c5d4d68b753)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3aee4c5d4d68b753)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3aee4c5d4d68b753)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3aee4c5d4d68b753)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3aee4c5d4d68b753)]
    fn reference_3aee4c5d4d68b753(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3aee4c5d4d68b753"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ba54f8b3ace62c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3BA54F8B3ACE62C8,
        GROUP_NAME,
        "count_pcre_a_za_z_1020_3ba54f8b3ace62c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ba54f8b3ace62c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ba54f8b3ace62c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ba54f8b3ace62c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ba54f8b3ace62c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ba54f8b3ace62c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ba54f8b3ace62c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ba54f8b3ace62c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ba54f8b3ace62c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ba54f8b3ace62c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ba54f8b3ace62c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ba54f8b3ace62c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ba54f8b3ace62c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ba54f8b3ace62c8)]
    fn native_3ba54f8b3ace62c8(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ba54f8b3ace62c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ba54f8b3ace62c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3BA54F8B3ACE62C8,
        GROUP_NAME,
        "count_rust_a_za_z_1020_3ba54f8b3ace62c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ba54f8b3ace62c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ba54f8b3ace62c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ba54f8b3ace62c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ba54f8b3ace62c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ba54f8b3ace62c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ba54f8b3ace62c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ba54f8b3ace62c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ba54f8b3ace62c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ba54f8b3ace62c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ba54f8b3ace62c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ba54f8b3ace62c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ba54f8b3ace62c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ba54f8b3ace62c8)]
    fn rust_3ba54f8b3ace62c8(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ba54f8b3ace62c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ba54f8b3ace62c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BA54F8B3ACE62C8,
        GROUP_NAME,
        "count_rust_a_za_z_1020_3ba54f8b3ace62c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ba54f8b3ace62c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ba54f8b3ace62c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ba54f8b3ace62c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ba54f8b3ace62c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ba54f8b3ace62c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ba54f8b3ace62c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ba54f8b3ace62c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ba54f8b3ace62c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ba54f8b3ace62c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ba54f8b3ace62c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ba54f8b3ace62c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ba54f8b3ace62c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ba54f8b3ace62c8)]
    fn reference_3ba54f8b3ace62c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ba54f8b3ace62c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_afe4dd6eecc2fd16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFE4DD6EECC2FD16,
        GROUP_NAME,
        "count_pcre_0_9a_f_2_afe4dd6eecc2fd16"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_afe4dd6eecc2fd16)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_afe4dd6eecc2fd16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_afe4dd6eecc2fd16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_afe4dd6eecc2fd16)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_afe4dd6eecc2fd16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_afe4dd6eecc2fd16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_afe4dd6eecc2fd16)]
    #[bench::zero_run(args = (7usize), setup = setup_native_afe4dd6eecc2fd16)]
    #[bench::space_run(args = (8usize), setup = setup_native_afe4dd6eecc2fd16)]
    #[bench::newline_run(args = (9usize), setup = setup_native_afe4dd6eecc2fd16)]
    #[bench::alternating(args = (10usize), setup = setup_native_afe4dd6eecc2fd16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_afe4dd6eecc2fd16)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_afe4dd6eecc2fd16)]
    fn native_afe4dd6eecc2fd16(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_afe4dd6eecc2fd16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afe4dd6eecc2fd16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFE4DD6EECC2FD16,
        GROUP_NAME,
        "count_rust_0_9a_f_2_afe4dd6eecc2fd16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afe4dd6eecc2fd16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afe4dd6eecc2fd16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afe4dd6eecc2fd16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afe4dd6eecc2fd16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afe4dd6eecc2fd16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afe4dd6eecc2fd16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afe4dd6eecc2fd16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afe4dd6eecc2fd16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afe4dd6eecc2fd16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afe4dd6eecc2fd16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afe4dd6eecc2fd16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afe4dd6eecc2fd16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afe4dd6eecc2fd16)]
    fn rust_afe4dd6eecc2fd16(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afe4dd6eecc2fd16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afe4dd6eecc2fd16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFE4DD6EECC2FD16,
        GROUP_NAME,
        "count_rust_0_9a_f_2_afe4dd6eecc2fd16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afe4dd6eecc2fd16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afe4dd6eecc2fd16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afe4dd6eecc2fd16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afe4dd6eecc2fd16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afe4dd6eecc2fd16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afe4dd6eecc2fd16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afe4dd6eecc2fd16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afe4dd6eecc2fd16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afe4dd6eecc2fd16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afe4dd6eecc2fd16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afe4dd6eecc2fd16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afe4dd6eecc2fd16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afe4dd6eecc2fd16)]
    fn reference_afe4dd6eecc2fd16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afe4dd6eecc2fd16"
        );
        std::hint::black_box(result)
    }
    fn setup_native_287737dedb0bda8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_287737DEDB0BDA8F,
        GROUP_NAME,
        "count_pcre_d_4_d_2_287737dedb0bda8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_287737dedb0bda8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_287737dedb0bda8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_287737dedb0bda8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_287737dedb0bda8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_287737dedb0bda8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_287737dedb0bda8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_287737dedb0bda8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_287737dedb0bda8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_287737dedb0bda8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_287737dedb0bda8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_287737dedb0bda8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_287737dedb0bda8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_287737dedb0bda8f)]
    fn native_287737dedb0bda8f(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_287737dedb0bda8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_287737dedb0bda8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_287737DEDB0BDA8F,
        GROUP_NAME,
        "count_rust_d_4_d_2_287737dedb0bda8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_287737dedb0bda8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_287737dedb0bda8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_287737dedb0bda8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_287737dedb0bda8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_287737dedb0bda8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_287737dedb0bda8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_287737dedb0bda8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_287737dedb0bda8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_287737dedb0bda8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_287737dedb0bda8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_287737dedb0bda8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_287737dedb0bda8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_287737dedb0bda8f)]
    fn rust_287737dedb0bda8f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_287737dedb0bda8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_287737dedb0bda8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_287737DEDB0BDA8F,
        GROUP_NAME,
        "count_rust_d_4_d_2_287737dedb0bda8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_287737dedb0bda8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_287737dedb0bda8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_287737dedb0bda8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_287737dedb0bda8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_287737dedb0bda8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_287737dedb0bda8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_287737dedb0bda8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_287737dedb0bda8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_287737dedb0bda8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_287737dedb0bda8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_287737dedb0bda8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_287737dedb0bda8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_287737dedb0bda8f)]
    fn reference_287737dedb0bda8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_287737dedb0bda8f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc2beafe5542ad71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC2BEAFE5542AD71,
        GROUP_NAME,
        "count_pcre_d_1_3_d_dc2beafe5542ad71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc2beafe5542ad71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc2beafe5542ad71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc2beafe5542ad71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc2beafe5542ad71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc2beafe5542ad71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc2beafe5542ad71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc2beafe5542ad71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc2beafe5542ad71)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc2beafe5542ad71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc2beafe5542ad71)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc2beafe5542ad71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc2beafe5542ad71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc2beafe5542ad71)]
    fn native_dc2beafe5542ad71(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc2beafe5542ad71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc2beafe5542ad71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC2BEAFE5542AD71,
        GROUP_NAME,
        "count_rust_d_1_3_d_dc2beafe5542ad71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc2beafe5542ad71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc2beafe5542ad71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc2beafe5542ad71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc2beafe5542ad71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc2beafe5542ad71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc2beafe5542ad71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc2beafe5542ad71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc2beafe5542ad71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc2beafe5542ad71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc2beafe5542ad71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc2beafe5542ad71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc2beafe5542ad71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc2beafe5542ad71)]
    fn rust_dc2beafe5542ad71(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc2beafe5542ad71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc2beafe5542ad71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC2BEAFE5542AD71,
        GROUP_NAME,
        "count_rust_d_1_3_d_dc2beafe5542ad71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc2beafe5542ad71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc2beafe5542ad71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc2beafe5542ad71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc2beafe5542ad71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc2beafe5542ad71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc2beafe5542ad71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc2beafe5542ad71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc2beafe5542ad71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc2beafe5542ad71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc2beafe5542ad71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc2beafe5542ad71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc2beafe5542ad71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc2beafe5542ad71)]
    fn reference_dc2beafe5542ad71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc2beafe5542ad71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d76b56f74f09354(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D76B56F74F09354,
        GROUP_NAME,
        "count_pcre_http_d_d_4d76b56f74f09354"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d76b56f74f09354)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d76b56f74f09354)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d76b56f74f09354)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d76b56f74f09354)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d76b56f74f09354)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d76b56f74f09354)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d76b56f74f09354)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d76b56f74f09354)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d76b56f74f09354)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d76b56f74f09354)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d76b56f74f09354)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d76b56f74f09354)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d76b56f74f09354)]
    fn native_4d76b56f74f09354(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d76b56f74f09354"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d76b56f74f09354(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D76B56F74F09354,
        GROUP_NAME,
        "count_rust_http_d_d_4d76b56f74f09354"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d76b56f74f09354)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d76b56f74f09354)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d76b56f74f09354)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d76b56f74f09354)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d76b56f74f09354)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d76b56f74f09354)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d76b56f74f09354)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d76b56f74f09354)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d76b56f74f09354)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d76b56f74f09354)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d76b56f74f09354)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d76b56f74f09354)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d76b56f74f09354)]
    fn rust_4d76b56f74f09354(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d76b56f74f09354"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d76b56f74f09354(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D76B56F74F09354,
        GROUP_NAME,
        "count_rust_http_d_d_4d76b56f74f09354"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d76b56f74f09354)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d76b56f74f09354)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d76b56f74f09354)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d76b56f74f09354)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d76b56f74f09354)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d76b56f74f09354)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d76b56f74f09354)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d76b56f74f09354)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d76b56f74f09354)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d76b56f74f09354)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d76b56f74f09354)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d76b56f74f09354)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d76b56f74f09354)]
    fn reference_4d76b56f74f09354(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d76b56f74f09354"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29246bc8561c3f8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29246BC8561C3F8C,
        GROUP_NAME,
        "count_pcre_s_ww_as_s_29246bc8561c3f8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29246bc8561c3f8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29246bc8561c3f8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29246bc8561c3f8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29246bc8561c3f8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29246bc8561c3f8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29246bc8561c3f8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29246bc8561c3f8c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29246bc8561c3f8c)]
    #[bench::space_run(args = (8usize), setup = setup_native_29246bc8561c3f8c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29246bc8561c3f8c)]
    #[bench::alternating(args = (10usize), setup = setup_native_29246bc8561c3f8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29246bc8561c3f8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29246bc8561c3f8c)]
    fn native_29246bc8561c3f8c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29246bc8561c3f8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29246bc8561c3f8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29246BC8561C3F8C,
        GROUP_NAME,
        "count_rust_s_ww_as_s_29246bc8561c3f8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29246bc8561c3f8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29246bc8561c3f8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29246bc8561c3f8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29246bc8561c3f8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29246bc8561c3f8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29246bc8561c3f8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29246bc8561c3f8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29246bc8561c3f8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29246bc8561c3f8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29246bc8561c3f8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29246bc8561c3f8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29246bc8561c3f8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29246bc8561c3f8c)]
    fn rust_29246bc8561c3f8c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29246bc8561c3f8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29246bc8561c3f8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29246BC8561C3F8C,
        GROUP_NAME,
        "count_rust_s_ww_as_s_29246bc8561c3f8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29246bc8561c3f8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29246bc8561c3f8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29246bc8561c3f8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29246bc8561c3f8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29246bc8561c3f8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29246bc8561c3f8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29246bc8561c3f8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29246bc8561c3f8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29246bc8561c3f8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29246bc8561c3f8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29246bc8561c3f8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29246bc8561c3f8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29246bc8561c3f8c)]
    fn reference_29246bc8561c3f8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29246bc8561c3f8c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea4996854376f9e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EA4996854376F9E9, GROUP_NAME, "count_pcre_s_d_ea4996854376f9e9")]
    #[bench::empty(args = (0usize), setup = setup_native_ea4996854376f9e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea4996854376f9e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea4996854376f9e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea4996854376f9e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea4996854376f9e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea4996854376f9e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea4996854376f9e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea4996854376f9e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea4996854376f9e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea4996854376f9e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea4996854376f9e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea4996854376f9e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea4996854376f9e9)]
    fn native_ea4996854376f9e9(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea4996854376f9e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea4996854376f9e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EA4996854376F9E9, GROUP_NAME, "count_rust_s_d_ea4996854376f9e9")]
    #[bench::empty(args = (0usize), setup = setup_rust_ea4996854376f9e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea4996854376f9e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea4996854376f9e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea4996854376f9e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea4996854376f9e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea4996854376f9e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea4996854376f9e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea4996854376f9e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea4996854376f9e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea4996854376f9e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea4996854376f9e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea4996854376f9e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea4996854376f9e9)]
    fn rust_ea4996854376f9e9(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea4996854376f9e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea4996854376f9e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA4996854376F9E9,
        GROUP_NAME,
        "count_rust_s_d_ea4996854376f9e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea4996854376f9e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea4996854376f9e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea4996854376f9e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea4996854376f9e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea4996854376f9e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea4996854376f9e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea4996854376f9e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea4996854376f9e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea4996854376f9e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea4996854376f9e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea4996854376f9e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea4996854376f9e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea4996854376f9e9)]
    fn reference_ea4996854376f9e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea4996854376f9e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e036958030f3d751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E036958030F3D751, GROUP_NAME, "count_pcre_s_s_e036958030f3d751")]
    #[bench::empty(args = (0usize), setup = setup_native_e036958030f3d751)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e036958030f3d751)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e036958030f3d751)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e036958030f3d751)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e036958030f3d751)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e036958030f3d751)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e036958030f3d751)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e036958030f3d751)]
    #[bench::space_run(args = (8usize), setup = setup_native_e036958030f3d751)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e036958030f3d751)]
    #[bench::alternating(args = (10usize), setup = setup_native_e036958030f3d751)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e036958030f3d751)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e036958030f3d751)]
    fn native_e036958030f3d751(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e036958030f3d751"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e036958030f3d751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E036958030F3D751, GROUP_NAME, "count_rust_s_s_e036958030f3d751")]
    #[bench::empty(args = (0usize), setup = setup_rust_e036958030f3d751)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e036958030f3d751)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e036958030f3d751)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e036958030f3d751)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e036958030f3d751)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e036958030f3d751)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e036958030f3d751)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e036958030f3d751)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e036958030f3d751)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e036958030f3d751)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e036958030f3d751)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e036958030f3d751)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e036958030f3d751)]
    fn rust_e036958030f3d751(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e036958030f3d751"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e036958030f3d751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E036958030F3D751,
        GROUP_NAME,
        "count_rust_s_s_e036958030f3d751"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e036958030f3d751)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e036958030f3d751)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e036958030f3d751)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e036958030f3d751)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e036958030f3d751)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e036958030f3d751)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e036958030f3d751)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e036958030f3d751)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e036958030f3d751)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e036958030f3d751)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e036958030f3d751)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e036958030f3d751)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e036958030f3d751)]
    fn reference_e036958030f3d751(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e036958030f3d751"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95f6ef97cf438a47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95F6EF97CF438A47,
        GROUP_NAME,
        "count_rust_n_cut_b_n_95f6ef97cf438a47"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95f6ef97cf438a47)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95f6ef97cf438a47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95f6ef97cf438a47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95f6ef97cf438a47)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95f6ef97cf438a47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95f6ef97cf438a47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95f6ef97cf438a47)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95f6ef97cf438a47)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95f6ef97cf438a47)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95f6ef97cf438a47)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95f6ef97cf438a47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95f6ef97cf438a47)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95f6ef97cf438a47)]
    fn rust_95f6ef97cf438a47(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95f6ef97cf438a47"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95f6ef97cf438a47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95F6EF97CF438A47,
        GROUP_NAME,
        "count_rust_n_cut_b_n_95f6ef97cf438a47"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95f6ef97cf438a47)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95f6ef97cf438a47)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95f6ef97cf438a47)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95f6ef97cf438a47)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95f6ef97cf438a47)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95f6ef97cf438a47)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95f6ef97cf438a47)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95f6ef97cf438a47)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95f6ef97cf438a47)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95f6ef97cf438a47)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95f6ef97cf438a47)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95f6ef97cf438a47)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95f6ef97cf438a47)]
    fn reference_95f6ef97cf438a47(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95f6ef97cf438a47"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fab59e49c9555c3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FAB59E49C9555C3A,
        GROUP_NAME,
        "count_rust_n_pod_b_n_fab59e49c9555c3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fab59e49c9555c3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fab59e49c9555c3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fab59e49c9555c3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fab59e49c9555c3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fab59e49c9555c3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fab59e49c9555c3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fab59e49c9555c3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fab59e49c9555c3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fab59e49c9555c3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fab59e49c9555c3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fab59e49c9555c3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fab59e49c9555c3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fab59e49c9555c3a)]
    fn rust_fab59e49c9555c3a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fab59e49c9555c3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fab59e49c9555c3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAB59E49C9555C3A,
        GROUP_NAME,
        "count_rust_n_pod_b_n_fab59e49c9555c3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fab59e49c9555c3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fab59e49c9555c3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fab59e49c9555c3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fab59e49c9555c3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fab59e49c9555c3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fab59e49c9555c3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fab59e49c9555c3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fab59e49c9555c3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fab59e49c9555c3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fab59e49c9555c3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fab59e49c9555c3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fab59e49c9555c3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fab59e49c9555c3a)]
    fn reference_fab59e49c9555c3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fab59e49c9555c3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a36dab5f4fb9947d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A36DAB5F4FB9947D,
        GROUP_NAME,
        "count_rust_d_b_b_l_a36dab5f4fb9947d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a36dab5f4fb9947d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a36dab5f4fb9947d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a36dab5f4fb9947d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a36dab5f4fb9947d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a36dab5f4fb9947d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a36dab5f4fb9947d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a36dab5f4fb9947d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a36dab5f4fb9947d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a36dab5f4fb9947d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a36dab5f4fb9947d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a36dab5f4fb9947d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a36dab5f4fb9947d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a36dab5f4fb9947d)]
    fn rust_a36dab5f4fb9947d(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a36dab5f4fb9947d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a36dab5f4fb9947d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A36DAB5F4FB9947D,
        GROUP_NAME,
        "count_rust_d_b_b_l_a36dab5f4fb9947d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a36dab5f4fb9947d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a36dab5f4fb9947d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a36dab5f4fb9947d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a36dab5f4fb9947d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a36dab5f4fb9947d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a36dab5f4fb9947d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a36dab5f4fb9947d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a36dab5f4fb9947d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a36dab5f4fb9947d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a36dab5f4fb9947d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a36dab5f4fb9947d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a36dab5f4fb9947d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a36dab5f4fb9947d)]
    fn reference_a36dab5f4fb9947d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a36dab5f4fb9947d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1a6f0ba77ccb6ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1A6F0BA77CCB6AE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d1a6f0ba77ccb6ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1a6f0ba77ccb6ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1a6f0ba77ccb6ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1a6f0ba77ccb6ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1a6f0ba77ccb6ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1a6f0ba77ccb6ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1a6f0ba77ccb6ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1a6f0ba77ccb6ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1a6f0ba77ccb6ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1a6f0ba77ccb6ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1a6f0ba77ccb6ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1a6f0ba77ccb6ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1a6f0ba77ccb6ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1a6f0ba77ccb6ae)]
    fn rust_d1a6f0ba77ccb6ae(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1a6f0ba77ccb6ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1a6f0ba77ccb6ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1A6F0BA77CCB6AE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d1a6f0ba77ccb6ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1a6f0ba77ccb6ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1a6f0ba77ccb6ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1a6f0ba77ccb6ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1a6f0ba77ccb6ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1a6f0ba77ccb6ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1a6f0ba77ccb6ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1a6f0ba77ccb6ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1a6f0ba77ccb6ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1a6f0ba77ccb6ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1a6f0ba77ccb6ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1a6f0ba77ccb6ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1a6f0ba77ccb6ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1a6f0ba77ccb6ae)]
    fn reference_d1a6f0ba77ccb6ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1a6f0ba77ccb6ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_137f9156e54e825d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_137F9156E54E825D,
        GROUP_NAME,
        "count_pcre_brave_s_137f9156e54e825d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_137f9156e54e825d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_137f9156e54e825d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_137f9156e54e825d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_137f9156e54e825d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_137f9156e54e825d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_137f9156e54e825d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_137f9156e54e825d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_137f9156e54e825d)]
    #[bench::space_run(args = (8usize), setup = setup_native_137f9156e54e825d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_137f9156e54e825d)]
    #[bench::alternating(args = (10usize), setup = setup_native_137f9156e54e825d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_137f9156e54e825d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_137f9156e54e825d)]
    fn native_137f9156e54e825d(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_137f9156e54e825d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_137f9156e54e825d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_137F9156E54E825D,
        GROUP_NAME,
        "count_rust_brave_s_137f9156e54e825d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_137f9156e54e825d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_137f9156e54e825d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_137f9156e54e825d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_137f9156e54e825d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_137f9156e54e825d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_137f9156e54e825d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_137f9156e54e825d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_137f9156e54e825d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_137f9156e54e825d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_137f9156e54e825d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_137f9156e54e825d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_137f9156e54e825d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_137f9156e54e825d)]
    fn rust_137f9156e54e825d(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_137f9156e54e825d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_137f9156e54e825d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_137F9156E54E825D,
        GROUP_NAME,
        "count_rust_brave_s_137f9156e54e825d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_137f9156e54e825d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_137f9156e54e825d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_137f9156e54e825d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_137f9156e54e825d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_137f9156e54e825d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_137f9156e54e825d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_137f9156e54e825d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_137f9156e54e825d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_137f9156e54e825d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_137f9156e54e825d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_137f9156e54e825d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_137f9156e54e825d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_137f9156e54e825d)]
    fn reference_137f9156e54e825d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_137f9156e54e825d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a6747aef817b4dc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A6747AEF817B4DC9,
        GROUP_NAME,
        "count_pcre_drop_table_a6747aef817b4dc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a6747aef817b4dc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a6747aef817b4dc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a6747aef817b4dc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a6747aef817b4dc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a6747aef817b4dc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a6747aef817b4dc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a6747aef817b4dc9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a6747aef817b4dc9)]
    #[bench::space_run(args = (8usize), setup = setup_native_a6747aef817b4dc9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a6747aef817b4dc9)]
    #[bench::alternating(args = (10usize), setup = setup_native_a6747aef817b4dc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a6747aef817b4dc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a6747aef817b4dc9)]
    fn native_a6747aef817b4dc9(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a6747aef817b4dc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6747aef817b4dc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6747AEF817B4DC9,
        GROUP_NAME,
        "count_rust_drop_table_a6747aef817b4dc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6747aef817b4dc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6747aef817b4dc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6747aef817b4dc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6747aef817b4dc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6747aef817b4dc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6747aef817b4dc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6747aef817b4dc9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6747aef817b4dc9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6747aef817b4dc9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6747aef817b4dc9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6747aef817b4dc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6747aef817b4dc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6747aef817b4dc9)]
    fn rust_a6747aef817b4dc9(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6747aef817b4dc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6747aef817b4dc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6747AEF817B4DC9,
        GROUP_NAME,
        "count_rust_drop_table_a6747aef817b4dc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6747aef817b4dc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6747aef817b4dc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6747aef817b4dc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6747aef817b4dc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6747aef817b4dc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6747aef817b4dc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6747aef817b4dc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6747aef817b4dc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6747aef817b4dc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6747aef817b4dc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6747aef817b4dc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6747aef817b4dc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6747aef817b4dc9)]
    fn reference_a6747aef817b4dc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6747aef817b4dc9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91a819d3909c03d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91A819D3909C03D4,
        GROUP_NAME,
        "count_pcre_lint_at_line_0_91a819d3909c03d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91a819d3909c03d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91a819d3909c03d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91a819d3909c03d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91a819d3909c03d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91a819d3909c03d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91a819d3909c03d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91a819d3909c03d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91a819d3909c03d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_91a819d3909c03d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91a819d3909c03d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_91a819d3909c03d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91a819d3909c03d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91a819d3909c03d4)]
    fn native_91a819d3909c03d4(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91a819d3909c03d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91a819d3909c03d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91A819D3909C03D4,
        GROUP_NAME,
        "count_rust_lint_at_line_0_91a819d3909c03d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91a819d3909c03d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91a819d3909c03d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91a819d3909c03d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91a819d3909c03d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91a819d3909c03d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91a819d3909c03d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91a819d3909c03d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91a819d3909c03d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91a819d3909c03d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91a819d3909c03d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91a819d3909c03d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91a819d3909c03d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91a819d3909c03d4)]
    fn rust_91a819d3909c03d4(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91a819d3909c03d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91a819d3909c03d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91A819D3909C03D4,
        GROUP_NAME,
        "count_rust_lint_at_line_0_91a819d3909c03d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91a819d3909c03d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91a819d3909c03d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91a819d3909c03d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91a819d3909c03d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91a819d3909c03d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91a819d3909c03d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91a819d3909c03d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91a819d3909c03d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91a819d3909c03d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91a819d3909c03d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91a819d3909c03d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91a819d3909c03d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91a819d3909c03d4)]
    fn reference_91a819d3909c03d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91a819d3909c03d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c7cd39c375cc2e02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C7CD39C375CC2E02,
        GROUP_NAME,
        "count_pcre_tarball_c7cd39c375cc2e02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c7cd39c375cc2e02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c7cd39c375cc2e02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c7cd39c375cc2e02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c7cd39c375cc2e02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c7cd39c375cc2e02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c7cd39c375cc2e02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c7cd39c375cc2e02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c7cd39c375cc2e02)]
    #[bench::space_run(args = (8usize), setup = setup_native_c7cd39c375cc2e02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c7cd39c375cc2e02)]
    #[bench::alternating(args = (10usize), setup = setup_native_c7cd39c375cc2e02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c7cd39c375cc2e02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c7cd39c375cc2e02)]
    fn native_c7cd39c375cc2e02(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c7cd39c375cc2e02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7cd39c375cc2e02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7CD39C375CC2E02,
        GROUP_NAME,
        "count_rust_tarball_c7cd39c375cc2e02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7cd39c375cc2e02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7cd39c375cc2e02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7cd39c375cc2e02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7cd39c375cc2e02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7cd39c375cc2e02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7cd39c375cc2e02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7cd39c375cc2e02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7cd39c375cc2e02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7cd39c375cc2e02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7cd39c375cc2e02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7cd39c375cc2e02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7cd39c375cc2e02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7cd39c375cc2e02)]
    fn rust_c7cd39c375cc2e02(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7cd39c375cc2e02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7cd39c375cc2e02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7CD39C375CC2E02,
        GROUP_NAME,
        "count_rust_tarball_c7cd39c375cc2e02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7cd39c375cc2e02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7cd39c375cc2e02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7cd39c375cc2e02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7cd39c375cc2e02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7cd39c375cc2e02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7cd39c375cc2e02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7cd39c375cc2e02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7cd39c375cc2e02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7cd39c375cc2e02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7cd39c375cc2e02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7cd39c375cc2e02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7cd39c375cc2e02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7cd39c375cc2e02)]
    fn reference_c7cd39c375cc2e02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7cd39c375cc2e02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03ac193136cd36c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03AC193136CD36C0,
        GROUP_NAME,
        "count_pcre_migration_d_php_03ac193136cd36c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03ac193136cd36c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03ac193136cd36c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03ac193136cd36c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03ac193136cd36c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03ac193136cd36c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03ac193136cd36c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03ac193136cd36c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03ac193136cd36c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_03ac193136cd36c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03ac193136cd36c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_03ac193136cd36c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03ac193136cd36c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03ac193136cd36c0)]
    fn native_03ac193136cd36c0(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03ac193136cd36c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03ac193136cd36c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03AC193136CD36C0,
        GROUP_NAME,
        "count_rust_migration_d_php_03ac193136cd36c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03ac193136cd36c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03ac193136cd36c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03ac193136cd36c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03ac193136cd36c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03ac193136cd36c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03ac193136cd36c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03ac193136cd36c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03ac193136cd36c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03ac193136cd36c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03ac193136cd36c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03ac193136cd36c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03ac193136cd36c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03ac193136cd36c0)]
    fn rust_03ac193136cd36c0(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03ac193136cd36c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03ac193136cd36c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03AC193136CD36C0,
        GROUP_NAME,
        "count_rust_migration_d_php_03ac193136cd36c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03ac193136cd36c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03ac193136cd36c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03ac193136cd36c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03ac193136cd36c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03ac193136cd36c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03ac193136cd36c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03ac193136cd36c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03ac193136cd36c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03ac193136cd36c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03ac193136cd36c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03ac193136cd36c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03ac193136cd36c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03ac193136cd36c0)]
    fn reference_03ac193136cd36c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03ac193136cd36c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a74a02ffd321963c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A74A02FFD321963C,
        GROUP_NAME,
        "count_pcre_extensions_w_a74a02ffd321963c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a74a02ffd321963c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a74a02ffd321963c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a74a02ffd321963c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a74a02ffd321963c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a74a02ffd321963c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a74a02ffd321963c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a74a02ffd321963c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a74a02ffd321963c)]
    #[bench::space_run(args = (8usize), setup = setup_native_a74a02ffd321963c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a74a02ffd321963c)]
    #[bench::alternating(args = (10usize), setup = setup_native_a74a02ffd321963c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a74a02ffd321963c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a74a02ffd321963c)]
    fn native_a74a02ffd321963c(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a74a02ffd321963c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a74a02ffd321963c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A74A02FFD321963C,
        GROUP_NAME,
        "count_rust_extensions_w_a74a02ffd321963c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a74a02ffd321963c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a74a02ffd321963c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a74a02ffd321963c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a74a02ffd321963c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a74a02ffd321963c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a74a02ffd321963c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a74a02ffd321963c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a74a02ffd321963c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a74a02ffd321963c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a74a02ffd321963c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a74a02ffd321963c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a74a02ffd321963c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a74a02ffd321963c)]
    fn rust_a74a02ffd321963c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a74a02ffd321963c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a74a02ffd321963c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A74A02FFD321963C,
        GROUP_NAME,
        "count_rust_extensions_w_a74a02ffd321963c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a74a02ffd321963c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a74a02ffd321963c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a74a02ffd321963c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a74a02ffd321963c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a74a02ffd321963c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a74a02ffd321963c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a74a02ffd321963c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a74a02ffd321963c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a74a02ffd321963c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a74a02ffd321963c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a74a02ffd321963c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a74a02ffd321963c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a74a02ffd321963c)]
    fn reference_a74a02ffd321963c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a74a02ffd321963c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e009b0103506f75a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E009B0103506F75A,
        GROUP_NAME,
        "count_pcre_apps_w_e009b0103506f75a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e009b0103506f75a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e009b0103506f75a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e009b0103506f75a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e009b0103506f75a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e009b0103506f75a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e009b0103506f75a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e009b0103506f75a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e009b0103506f75a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e009b0103506f75a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e009b0103506f75a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e009b0103506f75a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e009b0103506f75a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e009b0103506f75a)]
    fn native_e009b0103506f75a(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e009b0103506f75a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e009b0103506f75a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E009B0103506F75A,
        GROUP_NAME,
        "count_rust_apps_w_e009b0103506f75a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e009b0103506f75a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e009b0103506f75a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e009b0103506f75a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e009b0103506f75a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e009b0103506f75a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e009b0103506f75a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e009b0103506f75a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e009b0103506f75a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e009b0103506f75a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e009b0103506f75a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e009b0103506f75a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e009b0103506f75a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e009b0103506f75a)]
    fn rust_e009b0103506f75a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e009b0103506f75a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e009b0103506f75a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E009B0103506F75A,
        GROUP_NAME,
        "count_rust_apps_w_e009b0103506f75a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e009b0103506f75a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e009b0103506f75a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e009b0103506f75a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e009b0103506f75a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e009b0103506f75a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e009b0103506f75a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e009b0103506f75a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e009b0103506f75a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e009b0103506f75a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e009b0103506f75a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e009b0103506f75a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e009b0103506f75a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e009b0103506f75a)]
    fn reference_e009b0103506f75a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e009b0103506f75a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e1cbc8a78347dab7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E1CBC8A78347DAB7,
        GROUP_NAME,
        "count_pcre_skins_w_e1cbc8a78347dab7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e1cbc8a78347dab7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1cbc8a78347dab7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1cbc8a78347dab7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1cbc8a78347dab7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1cbc8a78347dab7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1cbc8a78347dab7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1cbc8a78347dab7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1cbc8a78347dab7)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1cbc8a78347dab7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1cbc8a78347dab7)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1cbc8a78347dab7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1cbc8a78347dab7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1cbc8a78347dab7)]
    fn native_e1cbc8a78347dab7(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1cbc8a78347dab7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1cbc8a78347dab7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1CBC8A78347DAB7,
        GROUP_NAME,
        "count_rust_skins_w_e1cbc8a78347dab7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1cbc8a78347dab7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1cbc8a78347dab7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1cbc8a78347dab7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1cbc8a78347dab7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1cbc8a78347dab7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1cbc8a78347dab7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1cbc8a78347dab7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1cbc8a78347dab7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1cbc8a78347dab7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1cbc8a78347dab7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1cbc8a78347dab7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1cbc8a78347dab7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1cbc8a78347dab7)]
    fn rust_e1cbc8a78347dab7(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1cbc8a78347dab7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1cbc8a78347dab7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1CBC8A78347DAB7,
        GROUP_NAME,
        "count_rust_skins_w_e1cbc8a78347dab7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1cbc8a78347dab7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1cbc8a78347dab7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1cbc8a78347dab7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1cbc8a78347dab7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1cbc8a78347dab7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1cbc8a78347dab7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1cbc8a78347dab7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1cbc8a78347dab7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1cbc8a78347dab7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1cbc8a78347dab7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1cbc8a78347dab7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1cbc8a78347dab7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1cbc8a78347dab7)]
    fn reference_e1cbc8a78347dab7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1cbc8a78347dab7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5e502c1b6f81b84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5E502C1B6F81B84,
        GROUP_NAME,
        "count_pcre_meta_inf_maven_pom_b5e502c1b6f81b84"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5e502c1b6f81b84)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5e502c1b6f81b84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5e502c1b6f81b84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5e502c1b6f81b84)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5e502c1b6f81b84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5e502c1b6f81b84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5e502c1b6f81b84)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5e502c1b6f81b84)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5e502c1b6f81b84)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5e502c1b6f81b84)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5e502c1b6f81b84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5e502c1b6f81b84)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5e502c1b6f81b84)]
    fn native_b5e502c1b6f81b84(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5e502c1b6f81b84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5e502c1b6f81b84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5E502C1B6F81B84,
        GROUP_NAME,
        "count_rust_meta_inf_maven_pom_b5e502c1b6f81b84"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5e502c1b6f81b84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5e502c1b6f81b84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5e502c1b6f81b84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5e502c1b6f81b84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5e502c1b6f81b84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5e502c1b6f81b84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5e502c1b6f81b84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5e502c1b6f81b84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5e502c1b6f81b84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5e502c1b6f81b84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5e502c1b6f81b84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5e502c1b6f81b84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5e502c1b6f81b84)]
    fn rust_b5e502c1b6f81b84(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5e502c1b6f81b84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5e502c1b6f81b84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5E502C1B6F81B84,
        GROUP_NAME,
        "count_rust_meta_inf_maven_pom_b5e502c1b6f81b84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5e502c1b6f81b84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5e502c1b6f81b84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5e502c1b6f81b84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5e502c1b6f81b84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5e502c1b6f81b84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5e502c1b6f81b84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5e502c1b6f81b84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5e502c1b6f81b84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5e502c1b6f81b84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5e502c1b6f81b84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5e502c1b6f81b84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5e502c1b6f81b84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5e502c1b6f81b84)]
    fn reference_b5e502c1b6f81b84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5e502c1b6f81b84"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15338609c7d37935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15338609C7D37935,
        GROUP_NAME,
        "count_pcre_archive_refs_tags_tar_15338609c7d37935"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15338609c7d37935)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15338609c7d37935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15338609c7d37935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15338609c7d37935)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15338609c7d37935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15338609c7d37935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15338609c7d37935)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15338609c7d37935)]
    #[bench::space_run(args = (8usize), setup = setup_native_15338609c7d37935)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15338609c7d37935)]
    #[bench::alternating(args = (10usize), setup = setup_native_15338609c7d37935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15338609c7d37935)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15338609c7d37935)]
    fn native_15338609c7d37935(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15338609c7d37935"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15338609c7d37935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15338609C7D37935,
        GROUP_NAME,
        "count_rust_archive_refs_tags_tar_15338609c7d37935"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15338609c7d37935)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15338609c7d37935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15338609c7d37935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15338609c7d37935)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15338609c7d37935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15338609c7d37935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15338609c7d37935)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15338609c7d37935)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15338609c7d37935)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15338609c7d37935)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15338609c7d37935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15338609c7d37935)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15338609c7d37935)]
    fn rust_15338609c7d37935(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15338609c7d37935"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15338609c7d37935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15338609C7D37935,
        GROUP_NAME,
        "count_rust_archive_refs_tags_tar_15338609c7d37935"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15338609c7d37935)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15338609c7d37935)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15338609c7d37935)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15338609c7d37935)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15338609c7d37935)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15338609c7d37935)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15338609c7d37935)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15338609c7d37935)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15338609c7d37935)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15338609c7d37935)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15338609c7d37935)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15338609c7d37935)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15338609c7d37935)]
    fn reference_15338609c7d37935(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15338609c7d37935"
        );
        std::hint::black_box(result)
    }
    fn setup_native_188d58525ca803f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_188D58525CA803F8,
        GROUP_NAME,
        "count_pcre_w_action_188d58525ca803f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_188d58525ca803f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_188d58525ca803f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_188d58525ca803f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_188d58525ca803f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_188d58525ca803f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_188d58525ca803f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_188d58525ca803f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_188d58525ca803f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_188d58525ca803f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_188d58525ca803f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_188d58525ca803f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_188d58525ca803f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_188d58525ca803f8)]
    fn native_188d58525ca803f8(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_188d58525ca803f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_188d58525ca803f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_188D58525CA803F8,
        GROUP_NAME,
        "count_rust_w_action_188d58525ca803f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_188d58525ca803f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_188d58525ca803f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_188d58525ca803f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_188d58525ca803f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_188d58525ca803f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_188d58525ca803f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_188d58525ca803f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_188d58525ca803f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_188d58525ca803f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_188d58525ca803f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_188d58525ca803f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_188d58525ca803f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_188d58525ca803f8)]
    fn rust_188d58525ca803f8(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_188d58525ca803f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_188d58525ca803f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_188D58525CA803F8,
        GROUP_NAME,
        "count_rust_w_action_188d58525ca803f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_188d58525ca803f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_188d58525ca803f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_188d58525ca803f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_188d58525ca803f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_188d58525ca803f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_188d58525ca803f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_188d58525ca803f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_188d58525ca803f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_188d58525ca803f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_188d58525ca803f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_188d58525ca803f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_188d58525ca803f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_188d58525ca803f8)]
    fn reference_188d58525ca803f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_188d58525ca803f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_223c606f0eea6eac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_223C606F0EEA6EAC,
        GROUP_NAME,
        "count_pcre_archive_refs_tags_zip_223c606f0eea6eac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_223c606f0eea6eac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_223c606f0eea6eac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_223c606f0eea6eac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_223c606f0eea6eac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_223c606f0eea6eac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_223c606f0eea6eac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_223c606f0eea6eac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_223c606f0eea6eac)]
    #[bench::space_run(args = (8usize), setup = setup_native_223c606f0eea6eac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_223c606f0eea6eac)]
    #[bench::alternating(args = (10usize), setup = setup_native_223c606f0eea6eac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_223c606f0eea6eac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_223c606f0eea6eac)]
    fn native_223c606f0eea6eac(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_223c606f0eea6eac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_223c606f0eea6eac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_223C606F0EEA6EAC,
        GROUP_NAME,
        "count_rust_archive_refs_tags_zip_223c606f0eea6eac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_223c606f0eea6eac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_223c606f0eea6eac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_223c606f0eea6eac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_223c606f0eea6eac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_223c606f0eea6eac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_223c606f0eea6eac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_223c606f0eea6eac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_223c606f0eea6eac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_223c606f0eea6eac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_223c606f0eea6eac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_223c606f0eea6eac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_223c606f0eea6eac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_223c606f0eea6eac)]
    fn rust_223c606f0eea6eac(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_223c606f0eea6eac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_223c606f0eea6eac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_223C606F0EEA6EAC,
        GROUP_NAME,
        "count_rust_archive_refs_tags_zip_223c606f0eea6eac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_223c606f0eea6eac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_223c606f0eea6eac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_223c606f0eea6eac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_223c606f0eea6eac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_223c606f0eea6eac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_223c606f0eea6eac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_223c606f0eea6eac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_223c606f0eea6eac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_223c606f0eea6eac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_223c606f0eea6eac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_223c606f0eea6eac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_223c606f0eea6eac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_223c606f0eea6eac)]
    fn reference_223c606f0eea6eac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_223c606f0eea6eac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55625f321a0e9265(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55625F321A0E9265,
        GROUP_NAME,
        "count_pcre_archive_zip_55625f321a0e9265"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55625f321a0e9265)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55625f321a0e9265)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55625f321a0e9265)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55625f321a0e9265)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55625f321a0e9265)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55625f321a0e9265)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55625f321a0e9265)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55625f321a0e9265)]
    #[bench::space_run(args = (8usize), setup = setup_native_55625f321a0e9265)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55625f321a0e9265)]
    #[bench::alternating(args = (10usize), setup = setup_native_55625f321a0e9265)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55625f321a0e9265)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55625f321a0e9265)]
    fn native_55625f321a0e9265(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55625f321a0e9265"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55625f321a0e9265(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55625F321A0E9265,
        GROUP_NAME,
        "count_rust_archive_zip_55625f321a0e9265"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55625f321a0e9265)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55625f321a0e9265)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55625f321a0e9265)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55625f321a0e9265)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55625f321a0e9265)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55625f321a0e9265)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55625f321a0e9265)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55625f321a0e9265)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55625f321a0e9265)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55625f321a0e9265)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55625f321a0e9265)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55625f321a0e9265)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55625f321a0e9265)]
    fn rust_55625f321a0e9265(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55625f321a0e9265"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55625f321a0e9265(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55625F321A0E9265,
        GROUP_NAME,
        "count_rust_archive_zip_55625f321a0e9265"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55625f321a0e9265)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55625f321a0e9265)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55625f321a0e9265)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55625f321a0e9265)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55625f321a0e9265)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55625f321a0e9265)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55625f321a0e9265)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55625f321a0e9265)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55625f321a0e9265)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55625f321a0e9265)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55625f321a0e9265)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55625f321a0e9265)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55625f321a0e9265)]
    fn reference_55625f321a0e9265(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55625f321a0e9265"
        );
        std::hint::black_box(result)
    }
    fn setup_native_750bf0376932336e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_750BF0376932336E,
        GROUP_NAME,
        "count_pcre_result_750bf0376932336e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_750bf0376932336e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_750bf0376932336e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_750bf0376932336e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_750bf0376932336e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_750bf0376932336e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_750bf0376932336e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_750bf0376932336e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_750bf0376932336e)]
    #[bench::space_run(args = (8usize), setup = setup_native_750bf0376932336e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_750bf0376932336e)]
    #[bench::alternating(args = (10usize), setup = setup_native_750bf0376932336e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_750bf0376932336e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_750bf0376932336e)]
    fn native_750bf0376932336e(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_750bf0376932336e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_750bf0376932336e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_750BF0376932336E,
        GROUP_NAME,
        "count_rust_result_750bf0376932336e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_750bf0376932336e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_750bf0376932336e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_750bf0376932336e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_750bf0376932336e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_750bf0376932336e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_750bf0376932336e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_750bf0376932336e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_750bf0376932336e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_750bf0376932336e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_750bf0376932336e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_750bf0376932336e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_750bf0376932336e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_750bf0376932336e)]
    fn rust_750bf0376932336e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_750bf0376932336e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_750bf0376932336e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_750BF0376932336E,
        GROUP_NAME,
        "count_rust_result_750bf0376932336e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_750bf0376932336e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_750bf0376932336e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_750bf0376932336e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_750bf0376932336e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_750bf0376932336e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_750bf0376932336e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_750bf0376932336e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_750bf0376932336e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_750bf0376932336e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_750bf0376932336e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_750bf0376932336e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_750bf0376932336e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_750bf0376932336e)]
    fn reference_750bf0376932336e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_750bf0376932336e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_820fac55c4a4e2f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_820FAC55C4A4E2F4,
        GROUP_NAME,
        "count_pcre_archive_tar_gz_820fac55c4a4e2f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_820fac55c4a4e2f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_820fac55c4a4e2f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_820fac55c4a4e2f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_820fac55c4a4e2f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_820fac55c4a4e2f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_820fac55c4a4e2f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_820fac55c4a4e2f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_820fac55c4a4e2f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_820fac55c4a4e2f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_820fac55c4a4e2f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_820fac55c4a4e2f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_820fac55c4a4e2f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_820fac55c4a4e2f4)]
    fn native_820fac55c4a4e2f4(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_820fac55c4a4e2f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_820fac55c4a4e2f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_820FAC55C4A4E2F4,
        GROUP_NAME,
        "count_rust_archive_tar_gz_820fac55c4a4e2f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_820fac55c4a4e2f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_820fac55c4a4e2f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_820fac55c4a4e2f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_820fac55c4a4e2f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_820fac55c4a4e2f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_820fac55c4a4e2f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_820fac55c4a4e2f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_820fac55c4a4e2f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_820fac55c4a4e2f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_820fac55c4a4e2f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_820fac55c4a4e2f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_820fac55c4a4e2f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_820fac55c4a4e2f4)]
    fn rust_820fac55c4a4e2f4(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_820fac55c4a4e2f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_820fac55c4a4e2f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_820FAC55C4A4E2F4,
        GROUP_NAME,
        "count_rust_archive_tar_gz_820fac55c4a4e2f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_820fac55c4a4e2f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_820fac55c4a4e2f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_820fac55c4a4e2f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_820fac55c4a4e2f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_820fac55c4a4e2f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_820fac55c4a4e2f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_820fac55c4a4e2f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_820fac55c4a4e2f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_820fac55c4a4e2f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_820fac55c4a4e2f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_820fac55c4a4e2f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_820fac55c4a4e2f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_820fac55c4a4e2f4)]
    fn reference_820fac55c4a4e2f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_820fac55c4a4e2f4"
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
                criterion::BenchmarkId::new(NATIVE_AB55F1A76F150D2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ab55f1a76f150d2e(regime);
                    bencher.iter(|| native_ab55f1a76f150d2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB55F1A76F150D2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab55f1a76f150d2e(regime);
                    bencher.iter(|| rust_ab55f1a76f150d2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB55F1A76F150D2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab55f1a76f150d2e(regime);
                    bencher.iter(|| reference_ab55f1a76f150d2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_376771FA30E7EA0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_376771fa30e7ea0d(regime);
                    bencher.iter(|| rust_376771fa30e7ea0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_376771FA30E7EA0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_376771fa30e7ea0d(regime);
                    bencher.iter(|| reference_376771fa30e7ea0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E31DDEDB219B7EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e31ddedb219b7eb(regime);
                    bencher.iter(|| native_1e31ddedb219b7eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E31DDEDB219B7EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e31ddedb219b7eb(regime);
                    bencher.iter(|| rust_1e31ddedb219b7eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E31DDEDB219B7EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e31ddedb219b7eb(regime);
                    bencher.iter(|| reference_1e31ddedb219b7eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CEF9D7E78703E9D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cef9d7e78703e9d1(regime);
                    bencher.iter(|| native_cef9d7e78703e9d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEF9D7E78703E9D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cef9d7e78703e9d1(regime);
                    bencher.iter(|| rust_cef9d7e78703e9d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEF9D7E78703E9D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cef9d7e78703e9d1(regime);
                    bencher.iter(|| reference_cef9d7e78703e9d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3AEE4C5D4D68B753.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3aee4c5d4d68b753(regime);
                    bencher.iter(|| native_3aee4c5d4d68b753(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AEE4C5D4D68B753.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3aee4c5d4d68b753(regime);
                    bencher.iter(|| rust_3aee4c5d4d68b753(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AEE4C5D4D68B753.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3aee4c5d4d68b753(regime);
                    bencher.iter(|| reference_3aee4c5d4d68b753(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3BA54F8B3ACE62C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ba54f8b3ace62c8(regime);
                    bencher.iter(|| native_3ba54f8b3ace62c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BA54F8B3ACE62C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ba54f8b3ace62c8(regime);
                    bencher.iter(|| rust_3ba54f8b3ace62c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BA54F8B3ACE62C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ba54f8b3ace62c8(regime);
                    bencher.iter(|| reference_3ba54f8b3ace62c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFE4DD6EECC2FD16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_afe4dd6eecc2fd16(regime);
                    bencher.iter(|| native_afe4dd6eecc2fd16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFE4DD6EECC2FD16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afe4dd6eecc2fd16(regime);
                    bencher.iter(|| rust_afe4dd6eecc2fd16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFE4DD6EECC2FD16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afe4dd6eecc2fd16(regime);
                    bencher.iter(|| reference_afe4dd6eecc2fd16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_287737DEDB0BDA8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_287737dedb0bda8f(regime);
                    bencher.iter(|| native_287737dedb0bda8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_287737DEDB0BDA8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_287737dedb0bda8f(regime);
                    bencher.iter(|| rust_287737dedb0bda8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_287737DEDB0BDA8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_287737dedb0bda8f(regime);
                    bencher.iter(|| reference_287737dedb0bda8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC2BEAFE5542AD71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc2beafe5542ad71(regime);
                    bencher.iter(|| native_dc2beafe5542ad71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC2BEAFE5542AD71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc2beafe5542ad71(regime);
                    bencher.iter(|| rust_dc2beafe5542ad71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC2BEAFE5542AD71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc2beafe5542ad71(regime);
                    bencher.iter(|| reference_dc2beafe5542ad71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D76B56F74F09354.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d76b56f74f09354(regime);
                    bencher.iter(|| native_4d76b56f74f09354(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D76B56F74F09354.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d76b56f74f09354(regime);
                    bencher.iter(|| rust_4d76b56f74f09354(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D76B56F74F09354.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d76b56f74f09354(regime);
                    bencher.iter(|| reference_4d76b56f74f09354(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29246BC8561C3F8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29246bc8561c3f8c(regime);
                    bencher.iter(|| native_29246bc8561c3f8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29246BC8561C3F8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29246bc8561c3f8c(regime);
                    bencher.iter(|| rust_29246bc8561c3f8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29246BC8561C3F8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29246bc8561c3f8c(regime);
                    bencher.iter(|| reference_29246bc8561c3f8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA4996854376F9E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea4996854376f9e9(regime);
                    bencher.iter(|| native_ea4996854376f9e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA4996854376F9E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea4996854376f9e9(regime);
                    bencher.iter(|| rust_ea4996854376f9e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA4996854376F9E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea4996854376f9e9(regime);
                    bencher.iter(|| reference_ea4996854376f9e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E036958030F3D751.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e036958030f3d751(regime);
                    bencher.iter(|| native_e036958030f3d751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E036958030F3D751.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e036958030f3d751(regime);
                    bencher.iter(|| rust_e036958030f3d751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E036958030F3D751.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e036958030f3d751(regime);
                    bencher.iter(|| reference_e036958030f3d751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95F6EF97CF438A47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95f6ef97cf438a47(regime);
                    bencher.iter(|| rust_95f6ef97cf438a47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95F6EF97CF438A47.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95f6ef97cf438a47(regime);
                    bencher.iter(|| reference_95f6ef97cf438a47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAB59E49C9555C3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fab59e49c9555c3a(regime);
                    bencher.iter(|| rust_fab59e49c9555c3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAB59E49C9555C3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fab59e49c9555c3a(regime);
                    bencher.iter(|| reference_fab59e49c9555c3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A36DAB5F4FB9947D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a36dab5f4fb9947d(regime);
                    bencher.iter(|| rust_a36dab5f4fb9947d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A36DAB5F4FB9947D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a36dab5f4fb9947d(regime);
                    bencher.iter(|| reference_a36dab5f4fb9947d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1A6F0BA77CCB6AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1a6f0ba77ccb6ae(regime);
                    bencher.iter(|| rust_d1a6f0ba77ccb6ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1A6F0BA77CCB6AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1a6f0ba77ccb6ae(regime);
                    bencher.iter(|| reference_d1a6f0ba77ccb6ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_137F9156E54E825D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_137f9156e54e825d(regime);
                    bencher.iter(|| native_137f9156e54e825d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_137F9156E54E825D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_137f9156e54e825d(regime);
                    bencher.iter(|| rust_137f9156e54e825d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_137F9156E54E825D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_137f9156e54e825d(regime);
                    bencher.iter(|| reference_137f9156e54e825d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A6747AEF817B4DC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a6747aef817b4dc9(regime);
                    bencher.iter(|| native_a6747aef817b4dc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6747AEF817B4DC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6747aef817b4dc9(regime);
                    bencher.iter(|| rust_a6747aef817b4dc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6747AEF817B4DC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6747aef817b4dc9(regime);
                    bencher.iter(|| reference_a6747aef817b4dc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91A819D3909C03D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91a819d3909c03d4(regime);
                    bencher.iter(|| native_91a819d3909c03d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91A819D3909C03D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91a819d3909c03d4(regime);
                    bencher.iter(|| rust_91a819d3909c03d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91A819D3909C03D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91a819d3909c03d4(regime);
                    bencher.iter(|| reference_91a819d3909c03d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C7CD39C375CC2E02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c7cd39c375cc2e02(regime);
                    bencher.iter(|| native_c7cd39c375cc2e02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7CD39C375CC2E02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7cd39c375cc2e02(regime);
                    bencher.iter(|| rust_c7cd39c375cc2e02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7CD39C375CC2E02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7cd39c375cc2e02(regime);
                    bencher.iter(|| reference_c7cd39c375cc2e02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03AC193136CD36C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03ac193136cd36c0(regime);
                    bencher.iter(|| native_03ac193136cd36c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03AC193136CD36C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03ac193136cd36c0(regime);
                    bencher.iter(|| rust_03ac193136cd36c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03AC193136CD36C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03ac193136cd36c0(regime);
                    bencher.iter(|| reference_03ac193136cd36c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A74A02FFD321963C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a74a02ffd321963c(regime);
                    bencher.iter(|| native_a74a02ffd321963c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A74A02FFD321963C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a74a02ffd321963c(regime);
                    bencher.iter(|| rust_a74a02ffd321963c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A74A02FFD321963C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a74a02ffd321963c(regime);
                    bencher.iter(|| reference_a74a02ffd321963c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E009B0103506F75A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e009b0103506f75a(regime);
                    bencher.iter(|| native_e009b0103506f75a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E009B0103506F75A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e009b0103506f75a(regime);
                    bencher.iter(|| rust_e009b0103506f75a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E009B0103506F75A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e009b0103506f75a(regime);
                    bencher.iter(|| reference_e009b0103506f75a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E1CBC8A78347DAB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1cbc8a78347dab7(regime);
                    bencher.iter(|| native_e1cbc8a78347dab7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1CBC8A78347DAB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1cbc8a78347dab7(regime);
                    bencher.iter(|| rust_e1cbc8a78347dab7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1CBC8A78347DAB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1cbc8a78347dab7(regime);
                    bencher.iter(|| reference_e1cbc8a78347dab7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5E502C1B6F81B84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5e502c1b6f81b84(regime);
                    bencher.iter(|| native_b5e502c1b6f81b84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5E502C1B6F81B84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5e502c1b6f81b84(regime);
                    bencher.iter(|| rust_b5e502c1b6f81b84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5E502C1B6F81B84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5e502c1b6f81b84(regime);
                    bencher.iter(|| reference_b5e502c1b6f81b84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15338609C7D37935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15338609c7d37935(regime);
                    bencher.iter(|| native_15338609c7d37935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15338609C7D37935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15338609c7d37935(regime);
                    bencher.iter(|| rust_15338609c7d37935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15338609C7D37935.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15338609c7d37935(regime);
                    bencher.iter(|| reference_15338609c7d37935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_188D58525CA803F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_188d58525ca803f8(regime);
                    bencher.iter(|| native_188d58525ca803f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_188D58525CA803F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_188d58525ca803f8(regime);
                    bencher.iter(|| rust_188d58525ca803f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_188D58525CA803F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_188d58525ca803f8(regime);
                    bencher.iter(|| reference_188d58525ca803f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_223C606F0EEA6EAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_223c606f0eea6eac(regime);
                    bencher.iter(|| native_223c606f0eea6eac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_223C606F0EEA6EAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_223c606f0eea6eac(regime);
                    bencher.iter(|| rust_223c606f0eea6eac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_223C606F0EEA6EAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_223c606f0eea6eac(regime);
                    bencher.iter(|| reference_223c606f0eea6eac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55625F321A0E9265.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55625f321a0e9265(regime);
                    bencher.iter(|| native_55625f321a0e9265(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55625F321A0E9265.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55625f321a0e9265(regime);
                    bencher.iter(|| rust_55625f321a0e9265(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55625F321A0E9265.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55625f321a0e9265(regime);
                    bencher.iter(|| reference_55625f321a0e9265(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_750BF0376932336E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_750bf0376932336e(regime);
                    bencher.iter(|| native_750bf0376932336e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_750BF0376932336E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_750bf0376932336e(regime);
                    bencher.iter(|| rust_750bf0376932336e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_750BF0376932336E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_750bf0376932336e(regime);
                    bencher.iter(|| reference_750bf0376932336e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_820FAC55C4A4E2F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_820fac55c4a4e2f4(regime);
                    bencher.iter(|| native_820fac55c4a4e2f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_820FAC55C4A4E2F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_820fac55c4a4e2f4(regime);
                    bencher.iter(|| rust_820fac55c4a4e2f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_820FAC55C4A4E2F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_820fac55c4a4e2f4(regime);
                    bencher.iter(|| reference_820fac55c4a4e2f4(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_AB55F1A76F150D2E , RUST_AB55F1A76F150D2E , REFERENCE_AB55F1A76F150D2E , RUST_376771FA30E7EA0D , REFERENCE_376771FA30E7EA0D , NATIVE_1E31DDEDB219B7EB , RUST_1E31DDEDB219B7EB , REFERENCE_1E31DDEDB219B7EB , NATIVE_CEF9D7E78703E9D1 , RUST_CEF9D7E78703E9D1 , REFERENCE_CEF9D7E78703E9D1 , NATIVE_3AEE4C5D4D68B753 , RUST_3AEE4C5D4D68B753 , REFERENCE_3AEE4C5D4D68B753 , NATIVE_3BA54F8B3ACE62C8 , RUST_3BA54F8B3ACE62C8 , REFERENCE_3BA54F8B3ACE62C8 , NATIVE_AFE4DD6EECC2FD16 , RUST_AFE4DD6EECC2FD16 , REFERENCE_AFE4DD6EECC2FD16 , NATIVE_287737DEDB0BDA8F , RUST_287737DEDB0BDA8F , REFERENCE_287737DEDB0BDA8F , NATIVE_DC2BEAFE5542AD71 , RUST_DC2BEAFE5542AD71 , REFERENCE_DC2BEAFE5542AD71 , NATIVE_4D76B56F74F09354 , RUST_4D76B56F74F09354 , REFERENCE_4D76B56F74F09354 , NATIVE_29246BC8561C3F8C , RUST_29246BC8561C3F8C , REFERENCE_29246BC8561C3F8C , NATIVE_EA4996854376F9E9 , RUST_EA4996854376F9E9 , REFERENCE_EA4996854376F9E9 , NATIVE_E036958030F3D751 , RUST_E036958030F3D751 , REFERENCE_E036958030F3D751 , RUST_95F6EF97CF438A47 , REFERENCE_95F6EF97CF438A47 , RUST_FAB59E49C9555C3A , REFERENCE_FAB59E49C9555C3A , RUST_A36DAB5F4FB9947D , REFERENCE_A36DAB5F4FB9947D , RUST_D1A6F0BA77CCB6AE , REFERENCE_D1A6F0BA77CCB6AE , NATIVE_137F9156E54E825D , RUST_137F9156E54E825D , REFERENCE_137F9156E54E825D , NATIVE_A6747AEF817B4DC9 , RUST_A6747AEF817B4DC9 , REFERENCE_A6747AEF817B4DC9 , NATIVE_91A819D3909C03D4 , RUST_91A819D3909C03D4 , REFERENCE_91A819D3909C03D4 , NATIVE_C7CD39C375CC2E02 , RUST_C7CD39C375CC2E02 , REFERENCE_C7CD39C375CC2E02 , NATIVE_03AC193136CD36C0 , RUST_03AC193136CD36C0 , REFERENCE_03AC193136CD36C0 , NATIVE_A74A02FFD321963C , RUST_A74A02FFD321963C , REFERENCE_A74A02FFD321963C , NATIVE_E009B0103506F75A , RUST_E009B0103506F75A , REFERENCE_E009B0103506F75A , NATIVE_E1CBC8A78347DAB7 , RUST_E1CBC8A78347DAB7 , REFERENCE_E1CBC8A78347DAB7 , NATIVE_B5E502C1B6F81B84 , RUST_B5E502C1B6F81B84 , REFERENCE_B5E502C1B6F81B84 , NATIVE_15338609C7D37935 , RUST_15338609C7D37935 , REFERENCE_15338609C7D37935 , NATIVE_188D58525CA803F8 , RUST_188D58525CA803F8 , REFERENCE_188D58525CA803F8 , NATIVE_223C606F0EEA6EAC , RUST_223C606F0EEA6EAC , REFERENCE_223C606F0EEA6EAC , NATIVE_55625F321A0E9265 , RUST_55625F321A0E9265 , REFERENCE_55625F321A0E9265 , NATIVE_750BF0376932336E , RUST_750BF0376932336E , REFERENCE_750BF0376932336E , NATIVE_820FAC55C4A4E2F4 , RUST_820FAC55C4A4E2F4 , REFERENCE_820FAC55C4A4E2F4] , } , } ,);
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
