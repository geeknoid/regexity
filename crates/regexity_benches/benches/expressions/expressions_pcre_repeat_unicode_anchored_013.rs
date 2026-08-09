//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_013";
regexity::regex!(Native0, "^-?-?without-(.*)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^-?-?without-(.*)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^\\(?N?'(.*)'\\)?", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^\\(?N?'(.*)'\\)?", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(?:whatsapp:)?\\+[1-9]\\d{1,14}$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(?:whatsapp:)?\\+[1-9]\\d{1,14}$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^.\\s+-?\\d+\\s+\\S+\\s*(\\S*)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^.\\s+-?\\d+\\s+\\S+\\s*(\\S*)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^[a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*$",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^[a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[A-Za-z\\d][A-Za-z\\d\\-]*\\z", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[A-Za-z\\d][A-Za-z\\d\\-]*\\z", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff]*$",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff]*$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\A\\d[\\w.]*\\z", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\A\\d[\\w.]*\\z", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[\\w&&\\D]\\w*$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[\\w&&\\D]\\w*$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\A[a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*\\z",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\A[a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*\\z",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^[^#][^:]*:([^:]*):([^:]*):[^:]*:[^:]*:([^:])",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^[^#][^:]*:([^:]*):([^:]*):[^:]*:[^:]*:([^:])",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[^.].*\\.php$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[^.].*\\.php$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[^v][^.]*\\.[^.]+\\.", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[^v][^.]*\\.[^.]+\\.", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^.[^\\s]*\\@.*\\..*$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^.[^\\s]*\\@.*\\..*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[^.].*_.*_.*\\.php$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[^.].*_.*_.*\\.php$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\d\\d\\d\\s+(\\S.*)\\s*$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\d\\d\\d\\s+(\\S.*)\\s*$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^=([a-zA-Z].*)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^=([a-zA-Z].*)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^simple(\\w+\\d+):(.+):(.+):(.+)$",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^simple(\\w+\\d+):(.+):(.+):(.+)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^tests/([^/]+\\.php)$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^tests/([^/]+\\.php)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^net-tools (\\d+\\.\\d+)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^net-tools (\\d+\\.\\d+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^        '([^']+/[^']+)' => \\['(.+)'\\],$",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^        '([^']+/[^']+)' => \\['(.+)'\\],$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^pip (\\d+\\.\\d+\\.?\\d*).*$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^pip (\\d+\\.\\d+\\.?\\d*).*$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^# DerivedGeneralCategory-(\\d+\\.\\d+\\.\\d+)\\.txt",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^# DerivedGeneralCategory-(\\d+\\.\\d+\\.\\d+)\\.txt",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^# EastAsianWidth-(\\d+\\.\\d+\\.\\d+)\\.txt",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^# EastAsianWidth-(\\d+\\.\\d+\\.\\d+)\\.txt",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^SU (\\d{2}\\/\\d{2} \\d{2}:\\d{2}) ([\\+\\-]) ",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^SU (\\d{2}\\/\\d{2} \\d{2}:\\d{2}) ([\\+\\-]) ",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\{\\{(\\s*:[^\\}]+)\\}\\}$", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\{\\{(\\s*:[^\\}]+)\\}\\}$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\A ([^\\x0D\\x0A]* \\x0D?\\x0A)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\A ([^\\x0D\\x0A]* \\x0D?\\x0A)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^i:(-?[0-9]+);(.*)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^i:(-?[0-9]+);(.*)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^\\?->([a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff]*)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^\\?->([a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff]*)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^=item ([^=].*)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^=item ([^=].*)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^--([^-].*)$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^--([^-].*)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^--no-([^-]\\S*)$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^--no-([^-]\\S*)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10342usize,
        id: "726736fc2f715721",
        pattern: "^-?-?without-(.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
        index: 11730usize,
        id: "e1cc4ad8697890b2",
        pattern: "^\\(?N?'(.*)'\\)?",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/Schema/SqlserverSchemaDialect.php",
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
        index: 9323usize,
        id: "ba01d7596f2807a0",
        pattern: "^(?:whatsapp:)?\\+[1-9]\\d{1,14}$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Notifier/Bridge/Twilio/TwilioTransport.php",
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
        index: 10412usize,
        id: "069abed2945fc17d",
        pattern: "^.\\s+-?\\d+\\s+\\S+\\s*(\\S*)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/find-extremes",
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
        index: 11600usize,
        id: "1976f7ac2b7fd617",
        pattern: "^[a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/views/src/Plugin/views/PluginBase.php",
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
        index: 11189usize,
        id: "2008edaffb756f70",
        pattern: "^[A-Za-z\\d][A-Za-z\\d\\-]*\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI/urn.pm",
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
        index: 11604usize,
        id: "39ae0f91f935d561",
        pattern: "^[a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/src/Node/Printer/Printer.php",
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
        index: 7186usize,
        id: "63dc4e1e36c60de5",
        pattern: "\\A\\d[\\w.]*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 11286usize,
        id: "7c8f1cc137ea0571",
        pattern: "^[\\w&&\\D]\\w*$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/system_command.rb",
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
        index: 7157usize,
        id: "da7365dce7f4f3c4",
        pattern: "\\A[a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/Framework/MockObject/Generator/Generator.php",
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
        index: 11328usize,
        id: "5ca11083ea54c6bf",
        pattern: "^[^#][^:]*:([^:]*):([^:]*):[^:]*:[^:]*:([^:])",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/provider/package/aix.rb",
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
        index: 11348usize,
        id: "21e394d3661f61bf",
        pattern: "^[^.].*\\.php$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Transformations.php",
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
        index: 11405usize,
        id: "dd4920dbcea2df4e",
        pattern: "^[^v][^.]*\\.[^.]+\\.",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Module/Metadata.pm",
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
        index: 10411usize,
        id: "1042af121ff3d0ac",
        pattern: "^.[^\\s]*\\@.*\\..*$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/AttributeValidationTool.php",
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
        index: 11349usize,
        id: "75527cfb5d36140d",
        pattern: "^[^.].*_.*_.*\\.php$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Transformations.php",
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
        index: 11988usize,
        id: "757d2f78df365846",
        pattern: "^\\d\\d\\d\\s+(\\S.*)\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/password/drivers/poppassd.php",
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
        index: 10608usize,
        id: "ec3f355fe619e69f",
        pattern: "^=([a-zA-Z].*)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Module/Metadata.pm",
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
        index: 12848usize,
        id: "a994c81a183a5ce1",
        pattern: "^simple(\\w+\\d+):(.+):(.+):(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/includes/bootstrap.inc",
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
        index: 12871usize,
        id: "3985fe20bd17cfc4",
        pattern: "^tests/([^/]+\\.php)$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/scripts/ValidatePEAR/ValidatePEARPackageXML.php",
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
        index: 12730usize,
        id: "52f2715dd72e0a2d",
        pattern: "^net-tools (\\d+\\.\\d+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/provider/ifconfig.rb",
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
        index: 8576usize,
        id: "ebdd457eede0c81a",
        pattern: "^        '([^']+/[^']+)' => \\['(.+)'\\],$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Mime/Resources/bin/update_mime_types.php",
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
        index: 12785usize,
        id: "1ac354fe68929c68",
        pattern: "^pip (\\d+\\.\\d+\\.?\\d*).*$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/provider/package/pip.rb",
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
        index: 8644usize,
        id: "62f74bfde057cdc0",
        pattern: "^# DerivedGeneralCategory-(\\d+\\.\\d+\\.\\d+)\\.txt",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/String/Resources/WcswidthDataGenerator.php",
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
        index: 8645usize,
        id: "fed0d4f516637442",
        pattern: "^# EastAsianWidth-(\\d+\\.\\d+\\.\\d+)\\.txt",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/String/Resources/WcswidthDataGenerator.php",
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
        index: 10851usize,
        id: "280e429b78092c00",
        pattern: "^SU (\\d{2}\\/\\d{2} \\d{2}:\\d{2}) ([\\+\\-]) ",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_sulog.c",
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
        index: 12331usize,
        id: "bcea997aa8408f31",
        pattern: "^\\{\\{(\\s*:[^\\}]+)\\}\\}$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/traits/ParsableController.php",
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
        index: 6950usize,
        id: "c4192fd3ffa587f8",
        pattern: "\\A ([^\\x0D\\x0A]* \\x0D?\\x0A)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tiny.pm",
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
        index: 12669usize,
        id: "dc474c838ff8f080",
        pattern: "^i:(-?[0-9]+);(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/libs/upgradephp/upgrade.php",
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
        index: 11862usize,
        id: "4a52222490c9f002",
        pattern: "^\\?->([a-zA-Z_\\x80-\\xff][a-zA-Z0-9_\\x80-\\xff]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/lib/PhpParser/Lexer/TokenEmulator/NullsafeTokenEmulator.php",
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
        index: 10614usize,
        id: "5e638806fa964dd3",
        pattern: "^=item ([^=].*)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/pod/buildtoc",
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
        index: 10305usize,
        id: "a603c51032af042b",
        pattern: "^--([^-].*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/command_line/trollop.rb",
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
        index: 10329usize,
        id: "ac314bca06ec51fe",
        pattern: "^--no-([^-]\\S*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/command_line/trollop.rb",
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
    fn setup_native_726736fc2f715721(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_726736FC2F715721,
        GROUP_NAME,
        "count_pcre_without_726736fc2f715721"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_726736fc2f715721)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_726736fc2f715721)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_726736fc2f715721)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_726736fc2f715721)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_726736fc2f715721)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_726736fc2f715721)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_726736fc2f715721)]
    #[bench::zero_run(args = (7usize), setup = setup_native_726736fc2f715721)]
    #[bench::space_run(args = (8usize), setup = setup_native_726736fc2f715721)]
    #[bench::newline_run(args = (9usize), setup = setup_native_726736fc2f715721)]
    #[bench::alternating(args = (10usize), setup = setup_native_726736fc2f715721)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_726736fc2f715721)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_726736fc2f715721)]
    fn native_726736fc2f715721(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_726736fc2f715721"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_726736fc2f715721(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_726736FC2F715721,
        GROUP_NAME,
        "count_rust_without_726736fc2f715721"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_726736fc2f715721)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_726736fc2f715721)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_726736fc2f715721)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_726736fc2f715721)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_726736fc2f715721)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_726736fc2f715721)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_726736fc2f715721)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_726736fc2f715721)]
    #[bench::space_run(args = (8usize), setup = setup_rust_726736fc2f715721)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_726736fc2f715721)]
    #[bench::alternating(args = (10usize), setup = setup_rust_726736fc2f715721)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_726736fc2f715721)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_726736fc2f715721)]
    fn rust_726736fc2f715721(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_726736fc2f715721"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_726736fc2f715721(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_726736FC2F715721,
        GROUP_NAME,
        "count_rust_without_726736fc2f715721"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_726736fc2f715721)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_726736fc2f715721)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_726736fc2f715721)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_726736fc2f715721)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_726736fc2f715721)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_726736fc2f715721)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_726736fc2f715721)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_726736fc2f715721)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_726736fc2f715721)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_726736fc2f715721)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_726736fc2f715721)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_726736fc2f715721)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_726736fc2f715721)]
    fn reference_726736fc2f715721(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_726736fc2f715721"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e1cc4ad8697890b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E1CC4AD8697890B2, GROUP_NAME, "count_pcre_n_e1cc4ad8697890b2")]
    #[bench::empty(args = (0usize), setup = setup_native_e1cc4ad8697890b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1cc4ad8697890b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1cc4ad8697890b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1cc4ad8697890b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1cc4ad8697890b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1cc4ad8697890b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1cc4ad8697890b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1cc4ad8697890b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1cc4ad8697890b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1cc4ad8697890b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1cc4ad8697890b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1cc4ad8697890b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1cc4ad8697890b2)]
    fn native_e1cc4ad8697890b2(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1cc4ad8697890b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1cc4ad8697890b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E1CC4AD8697890B2, GROUP_NAME, "count_rust_n_e1cc4ad8697890b2")]
    #[bench::empty(args = (0usize), setup = setup_rust_e1cc4ad8697890b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1cc4ad8697890b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1cc4ad8697890b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1cc4ad8697890b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1cc4ad8697890b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1cc4ad8697890b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1cc4ad8697890b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1cc4ad8697890b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1cc4ad8697890b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1cc4ad8697890b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1cc4ad8697890b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1cc4ad8697890b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1cc4ad8697890b2)]
    fn rust_e1cc4ad8697890b2(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1cc4ad8697890b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1cc4ad8697890b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1CC4AD8697890B2,
        GROUP_NAME,
        "count_rust_n_e1cc4ad8697890b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1cc4ad8697890b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1cc4ad8697890b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1cc4ad8697890b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1cc4ad8697890b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1cc4ad8697890b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1cc4ad8697890b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1cc4ad8697890b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1cc4ad8697890b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1cc4ad8697890b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1cc4ad8697890b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1cc4ad8697890b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1cc4ad8697890b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1cc4ad8697890b2)]
    fn reference_e1cc4ad8697890b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1cc4ad8697890b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba01d7596f2807a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA01D7596F2807A0,
        GROUP_NAME,
        "count_pcre_whatsapp_1_9_d_ba01d7596f2807a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba01d7596f2807a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba01d7596f2807a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba01d7596f2807a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba01d7596f2807a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba01d7596f2807a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba01d7596f2807a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba01d7596f2807a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba01d7596f2807a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba01d7596f2807a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba01d7596f2807a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba01d7596f2807a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba01d7596f2807a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba01d7596f2807a0)]
    fn native_ba01d7596f2807a0(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba01d7596f2807a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba01d7596f2807a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA01D7596F2807A0,
        GROUP_NAME,
        "count_rust_whatsapp_1_9_d_ba01d7596f2807a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba01d7596f2807a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba01d7596f2807a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba01d7596f2807a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba01d7596f2807a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba01d7596f2807a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba01d7596f2807a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba01d7596f2807a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba01d7596f2807a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba01d7596f2807a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba01d7596f2807a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba01d7596f2807a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba01d7596f2807a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba01d7596f2807a0)]
    fn rust_ba01d7596f2807a0(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba01d7596f2807a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba01d7596f2807a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA01D7596F2807A0,
        GROUP_NAME,
        "count_rust_whatsapp_1_9_d_ba01d7596f2807a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba01d7596f2807a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba01d7596f2807a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba01d7596f2807a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba01d7596f2807a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba01d7596f2807a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba01d7596f2807a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba01d7596f2807a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba01d7596f2807a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba01d7596f2807a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba01d7596f2807a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba01d7596f2807a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba01d7596f2807a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba01d7596f2807a0)]
    fn reference_ba01d7596f2807a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba01d7596f2807a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_069abed2945fc17d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_069ABED2945FC17D,
        GROUP_NAME,
        "count_pcre_s_d_s_s_069abed2945fc17d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_069abed2945fc17d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_069abed2945fc17d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_069abed2945fc17d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_069abed2945fc17d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_069abed2945fc17d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_069abed2945fc17d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_069abed2945fc17d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_069abed2945fc17d)]
    #[bench::space_run(args = (8usize), setup = setup_native_069abed2945fc17d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_069abed2945fc17d)]
    #[bench::alternating(args = (10usize), setup = setup_native_069abed2945fc17d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_069abed2945fc17d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_069abed2945fc17d)]
    fn native_069abed2945fc17d(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_069abed2945fc17d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_069abed2945fc17d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_069ABED2945FC17D,
        GROUP_NAME,
        "count_rust_s_d_s_s_069abed2945fc17d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_069abed2945fc17d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_069abed2945fc17d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_069abed2945fc17d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_069abed2945fc17d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_069abed2945fc17d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_069abed2945fc17d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_069abed2945fc17d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_069abed2945fc17d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_069abed2945fc17d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_069abed2945fc17d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_069abed2945fc17d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_069abed2945fc17d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_069abed2945fc17d)]
    fn rust_069abed2945fc17d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_069abed2945fc17d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_069abed2945fc17d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_069ABED2945FC17D,
        GROUP_NAME,
        "count_rust_s_d_s_s_069abed2945fc17d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_069abed2945fc17d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_069abed2945fc17d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_069abed2945fc17d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_069abed2945fc17d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_069abed2945fc17d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_069abed2945fc17d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_069abed2945fc17d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_069abed2945fc17d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_069abed2945fc17d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_069abed2945fc17d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_069abed2945fc17d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_069abed2945fc17d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_069abed2945fc17d)]
    fn reference_069abed2945fc17d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_069abed2945fc17d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1976f7ac2b7fd617(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1976F7AC2B7FD617,
        GROUP_NAME,
        "count_pcre_a_za_z_x7f_1976f7ac2b7fd617"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1976f7ac2b7fd617)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1976f7ac2b7fd617)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1976f7ac2b7fd617)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1976f7ac2b7fd617)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1976f7ac2b7fd617)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1976f7ac2b7fd617)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1976f7ac2b7fd617)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1976f7ac2b7fd617)]
    #[bench::space_run(args = (8usize), setup = setup_native_1976f7ac2b7fd617)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1976f7ac2b7fd617)]
    #[bench::alternating(args = (10usize), setup = setup_native_1976f7ac2b7fd617)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1976f7ac2b7fd617)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1976f7ac2b7fd617)]
    fn native_1976f7ac2b7fd617(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1976f7ac2b7fd617"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1976f7ac2b7fd617(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1976F7AC2B7FD617,
        GROUP_NAME,
        "count_rust_a_za_z_x7f_1976f7ac2b7fd617"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1976f7ac2b7fd617)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1976f7ac2b7fd617)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1976f7ac2b7fd617)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1976f7ac2b7fd617)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1976f7ac2b7fd617)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1976f7ac2b7fd617)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1976f7ac2b7fd617)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1976f7ac2b7fd617)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1976f7ac2b7fd617)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1976f7ac2b7fd617)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1976f7ac2b7fd617)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1976f7ac2b7fd617)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1976f7ac2b7fd617)]
    fn rust_1976f7ac2b7fd617(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1976f7ac2b7fd617"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1976f7ac2b7fd617(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1976F7AC2B7FD617,
        GROUP_NAME,
        "count_rust_a_za_z_x7f_1976f7ac2b7fd617"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1976f7ac2b7fd617)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1976f7ac2b7fd617)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1976f7ac2b7fd617)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1976f7ac2b7fd617)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1976f7ac2b7fd617)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1976f7ac2b7fd617)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1976f7ac2b7fd617)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1976f7ac2b7fd617)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1976f7ac2b7fd617)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1976f7ac2b7fd617)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1976f7ac2b7fd617)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1976f7ac2b7fd617)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1976f7ac2b7fd617)]
    fn reference_1976f7ac2b7fd617(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1976f7ac2b7fd617"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2008edaffb756f70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2008EDAFFB756F70,
        GROUP_NAME,
        "count_rust_a_za_z_d_2008edaffb756f70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2008edaffb756f70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2008edaffb756f70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2008edaffb756f70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2008edaffb756f70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2008edaffb756f70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2008edaffb756f70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2008edaffb756f70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2008edaffb756f70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2008edaffb756f70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2008edaffb756f70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2008edaffb756f70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2008edaffb756f70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2008edaffb756f70)]
    fn rust_2008edaffb756f70(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2008edaffb756f70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2008edaffb756f70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2008EDAFFB756F70,
        GROUP_NAME,
        "count_rust_a_za_z_d_2008edaffb756f70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2008edaffb756f70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2008edaffb756f70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2008edaffb756f70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2008edaffb756f70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2008edaffb756f70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2008edaffb756f70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2008edaffb756f70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2008edaffb756f70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2008edaffb756f70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2008edaffb756f70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2008edaffb756f70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2008edaffb756f70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2008edaffb756f70)]
    fn reference_2008edaffb756f70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2008edaffb756f70"
        );
        std::hint::black_box(result)
    }
    fn setup_native_39ae0f91f935d561(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_39AE0F91F935D561,
        GROUP_NAME,
        "count_pcre_a_za_z_x80_39ae0f91f935d561"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_39ae0f91f935d561)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_39ae0f91f935d561)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_39ae0f91f935d561)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_39ae0f91f935d561)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_39ae0f91f935d561)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_39ae0f91f935d561)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_39ae0f91f935d561)]
    #[bench::zero_run(args = (7usize), setup = setup_native_39ae0f91f935d561)]
    #[bench::space_run(args = (8usize), setup = setup_native_39ae0f91f935d561)]
    #[bench::newline_run(args = (9usize), setup = setup_native_39ae0f91f935d561)]
    #[bench::alternating(args = (10usize), setup = setup_native_39ae0f91f935d561)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_39ae0f91f935d561)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_39ae0f91f935d561)]
    fn native_39ae0f91f935d561(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_39ae0f91f935d561"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39ae0f91f935d561(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39AE0F91F935D561,
        GROUP_NAME,
        "count_rust_a_za_z_x80_39ae0f91f935d561"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39ae0f91f935d561)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39ae0f91f935d561)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39ae0f91f935d561)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39ae0f91f935d561)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39ae0f91f935d561)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39ae0f91f935d561)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39ae0f91f935d561)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39ae0f91f935d561)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39ae0f91f935d561)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39ae0f91f935d561)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39ae0f91f935d561)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39ae0f91f935d561)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39ae0f91f935d561)]
    fn rust_39ae0f91f935d561(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39ae0f91f935d561"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39ae0f91f935d561(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39AE0F91F935D561,
        GROUP_NAME,
        "count_rust_a_za_z_x80_39ae0f91f935d561"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39ae0f91f935d561)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39ae0f91f935d561)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39ae0f91f935d561)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39ae0f91f935d561)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39ae0f91f935d561)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39ae0f91f935d561)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39ae0f91f935d561)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39ae0f91f935d561)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39ae0f91f935d561)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39ae0f91f935d561)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39ae0f91f935d561)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39ae0f91f935d561)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39ae0f91f935d561)]
    fn reference_39ae0f91f935d561(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39ae0f91f935d561"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63dc4e1e36c60de5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63DC4E1E36C60DE5,
        GROUP_NAME,
        "count_rust_a_d_w_z_63dc4e1e36c60de5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63dc4e1e36c60de5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63dc4e1e36c60de5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63dc4e1e36c60de5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63dc4e1e36c60de5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63dc4e1e36c60de5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63dc4e1e36c60de5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63dc4e1e36c60de5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63dc4e1e36c60de5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63dc4e1e36c60de5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63dc4e1e36c60de5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63dc4e1e36c60de5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63dc4e1e36c60de5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63dc4e1e36c60de5)]
    fn rust_63dc4e1e36c60de5(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63dc4e1e36c60de5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63dc4e1e36c60de5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63DC4E1E36C60DE5,
        GROUP_NAME,
        "count_rust_a_d_w_z_63dc4e1e36c60de5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63dc4e1e36c60de5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63dc4e1e36c60de5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63dc4e1e36c60de5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63dc4e1e36c60de5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63dc4e1e36c60de5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63dc4e1e36c60de5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63dc4e1e36c60de5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63dc4e1e36c60de5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63dc4e1e36c60de5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63dc4e1e36c60de5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63dc4e1e36c60de5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63dc4e1e36c60de5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63dc4e1e36c60de5)]
    fn reference_63dc4e1e36c60de5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63dc4e1e36c60de5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c8f1cc137ea0571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C8F1CC137EA0571,
        GROUP_NAME,
        "count_pcre_w_d_w_7c8f1cc137ea0571"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c8f1cc137ea0571)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c8f1cc137ea0571)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c8f1cc137ea0571)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c8f1cc137ea0571)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c8f1cc137ea0571)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c8f1cc137ea0571)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c8f1cc137ea0571)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c8f1cc137ea0571)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c8f1cc137ea0571)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c8f1cc137ea0571)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c8f1cc137ea0571)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c8f1cc137ea0571)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c8f1cc137ea0571)]
    fn native_7c8f1cc137ea0571(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c8f1cc137ea0571"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c8f1cc137ea0571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7C8F1CC137EA0571, GROUP_NAME, "count_rust_w_d_w_7c8f1cc137ea0571")]
    #[bench::empty(args = (0usize), setup = setup_rust_7c8f1cc137ea0571)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c8f1cc137ea0571)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c8f1cc137ea0571)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c8f1cc137ea0571)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c8f1cc137ea0571)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c8f1cc137ea0571)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c8f1cc137ea0571)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c8f1cc137ea0571)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c8f1cc137ea0571)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c8f1cc137ea0571)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c8f1cc137ea0571)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c8f1cc137ea0571)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c8f1cc137ea0571)]
    fn rust_7c8f1cc137ea0571(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c8f1cc137ea0571"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c8f1cc137ea0571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C8F1CC137EA0571,
        GROUP_NAME,
        "count_rust_w_d_w_7c8f1cc137ea0571"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c8f1cc137ea0571)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c8f1cc137ea0571)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c8f1cc137ea0571)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c8f1cc137ea0571)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c8f1cc137ea0571)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c8f1cc137ea0571)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c8f1cc137ea0571)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c8f1cc137ea0571)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c8f1cc137ea0571)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c8f1cc137ea0571)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c8f1cc137ea0571)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c8f1cc137ea0571)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c8f1cc137ea0571)]
    fn reference_7c8f1cc137ea0571(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c8f1cc137ea0571"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da7365dce7f4f3c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA7365DCE7F4F3C4,
        GROUP_NAME,
        "count_rust_a_a_za_z_da7365dce7f4f3c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da7365dce7f4f3c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da7365dce7f4f3c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da7365dce7f4f3c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da7365dce7f4f3c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da7365dce7f4f3c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da7365dce7f4f3c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da7365dce7f4f3c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da7365dce7f4f3c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da7365dce7f4f3c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da7365dce7f4f3c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da7365dce7f4f3c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da7365dce7f4f3c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da7365dce7f4f3c4)]
    fn rust_da7365dce7f4f3c4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da7365dce7f4f3c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da7365dce7f4f3c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA7365DCE7F4F3C4,
        GROUP_NAME,
        "count_rust_a_a_za_z_da7365dce7f4f3c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da7365dce7f4f3c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da7365dce7f4f3c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da7365dce7f4f3c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da7365dce7f4f3c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da7365dce7f4f3c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da7365dce7f4f3c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da7365dce7f4f3c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da7365dce7f4f3c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da7365dce7f4f3c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da7365dce7f4f3c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da7365dce7f4f3c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da7365dce7f4f3c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da7365dce7f4f3c4)]
    fn reference_da7365dce7f4f3c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da7365dce7f4f3c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ca11083ea54c6bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CA11083EA54C6BF,
        GROUP_NAME,
        "count_rust_pattern_5ca11083ea54c6bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ca11083ea54c6bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ca11083ea54c6bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ca11083ea54c6bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ca11083ea54c6bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ca11083ea54c6bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ca11083ea54c6bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ca11083ea54c6bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ca11083ea54c6bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ca11083ea54c6bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ca11083ea54c6bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ca11083ea54c6bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ca11083ea54c6bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ca11083ea54c6bf)]
    fn rust_5ca11083ea54c6bf(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ca11083ea54c6bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ca11083ea54c6bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CA11083EA54C6BF,
        GROUP_NAME,
        "count_rust_pattern_5ca11083ea54c6bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ca11083ea54c6bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ca11083ea54c6bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ca11083ea54c6bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ca11083ea54c6bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ca11083ea54c6bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ca11083ea54c6bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ca11083ea54c6bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ca11083ea54c6bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ca11083ea54c6bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ca11083ea54c6bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ca11083ea54c6bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ca11083ea54c6bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ca11083ea54c6bf)]
    fn reference_5ca11083ea54c6bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ca11083ea54c6bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_21e394d3661f61bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_21E394D3661F61BF, GROUP_NAME, "count_pcre_php_21e394d3661f61bf")]
    #[bench::empty(args = (0usize), setup = setup_native_21e394d3661f61bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_21e394d3661f61bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_21e394d3661f61bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_21e394d3661f61bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_21e394d3661f61bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_21e394d3661f61bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_21e394d3661f61bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_21e394d3661f61bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_21e394d3661f61bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_21e394d3661f61bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_21e394d3661f61bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_21e394d3661f61bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_21e394d3661f61bf)]
    fn native_21e394d3661f61bf(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_21e394d3661f61bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21e394d3661f61bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_21E394D3661F61BF, GROUP_NAME, "count_rust_php_21e394d3661f61bf")]
    #[bench::empty(args = (0usize), setup = setup_rust_21e394d3661f61bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21e394d3661f61bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21e394d3661f61bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21e394d3661f61bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21e394d3661f61bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21e394d3661f61bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21e394d3661f61bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21e394d3661f61bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21e394d3661f61bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21e394d3661f61bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21e394d3661f61bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21e394d3661f61bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21e394d3661f61bf)]
    fn rust_21e394d3661f61bf(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21e394d3661f61bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21e394d3661f61bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21E394D3661F61BF,
        GROUP_NAME,
        "count_rust_php_21e394d3661f61bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21e394d3661f61bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21e394d3661f61bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21e394d3661f61bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21e394d3661f61bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21e394d3661f61bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21e394d3661f61bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21e394d3661f61bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21e394d3661f61bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21e394d3661f61bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21e394d3661f61bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21e394d3661f61bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21e394d3661f61bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21e394d3661f61bf)]
    fn reference_21e394d3661f61bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21e394d3661f61bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd4920dbcea2df4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DD4920DBCEA2DF4E, GROUP_NAME, "count_rust_v_dd4920dbcea2df4e")]
    #[bench::empty(args = (0usize), setup = setup_rust_dd4920dbcea2df4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd4920dbcea2df4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd4920dbcea2df4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd4920dbcea2df4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd4920dbcea2df4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd4920dbcea2df4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd4920dbcea2df4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd4920dbcea2df4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd4920dbcea2df4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd4920dbcea2df4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd4920dbcea2df4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd4920dbcea2df4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd4920dbcea2df4e)]
    fn rust_dd4920dbcea2df4e(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd4920dbcea2df4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd4920dbcea2df4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD4920DBCEA2DF4E,
        GROUP_NAME,
        "count_rust_v_dd4920dbcea2df4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd4920dbcea2df4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd4920dbcea2df4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd4920dbcea2df4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd4920dbcea2df4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd4920dbcea2df4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd4920dbcea2df4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd4920dbcea2df4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd4920dbcea2df4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd4920dbcea2df4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd4920dbcea2df4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd4920dbcea2df4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd4920dbcea2df4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd4920dbcea2df4e)]
    fn reference_dd4920dbcea2df4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd4920dbcea2df4e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1042af121ff3d0ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1042AF121FF3D0AC, GROUP_NAME, "count_pcre_s_1042af121ff3d0ac")]
    #[bench::empty(args = (0usize), setup = setup_native_1042af121ff3d0ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1042af121ff3d0ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1042af121ff3d0ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1042af121ff3d0ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1042af121ff3d0ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1042af121ff3d0ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1042af121ff3d0ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1042af121ff3d0ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_1042af121ff3d0ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1042af121ff3d0ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_1042af121ff3d0ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1042af121ff3d0ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1042af121ff3d0ac)]
    fn native_1042af121ff3d0ac(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1042af121ff3d0ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1042af121ff3d0ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1042AF121FF3D0AC, GROUP_NAME, "count_rust_s_1042af121ff3d0ac")]
    #[bench::empty(args = (0usize), setup = setup_rust_1042af121ff3d0ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1042af121ff3d0ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1042af121ff3d0ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1042af121ff3d0ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1042af121ff3d0ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1042af121ff3d0ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1042af121ff3d0ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1042af121ff3d0ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1042af121ff3d0ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1042af121ff3d0ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1042af121ff3d0ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1042af121ff3d0ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1042af121ff3d0ac)]
    fn rust_1042af121ff3d0ac(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1042af121ff3d0ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1042af121ff3d0ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1042AF121FF3D0AC,
        GROUP_NAME,
        "count_rust_s_1042af121ff3d0ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1042af121ff3d0ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1042af121ff3d0ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1042af121ff3d0ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1042af121ff3d0ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1042af121ff3d0ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1042af121ff3d0ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1042af121ff3d0ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1042af121ff3d0ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1042af121ff3d0ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1042af121ff3d0ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1042af121ff3d0ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1042af121ff3d0ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1042af121ff3d0ac)]
    fn reference_1042af121ff3d0ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1042af121ff3d0ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75527cfb5d36140d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_75527CFB5D36140D, GROUP_NAME, "count_pcre_php_75527cfb5d36140d")]
    #[bench::empty(args = (0usize), setup = setup_native_75527cfb5d36140d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75527cfb5d36140d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75527cfb5d36140d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75527cfb5d36140d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75527cfb5d36140d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75527cfb5d36140d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75527cfb5d36140d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75527cfb5d36140d)]
    #[bench::space_run(args = (8usize), setup = setup_native_75527cfb5d36140d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75527cfb5d36140d)]
    #[bench::alternating(args = (10usize), setup = setup_native_75527cfb5d36140d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75527cfb5d36140d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75527cfb5d36140d)]
    fn native_75527cfb5d36140d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75527cfb5d36140d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75527cfb5d36140d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_75527CFB5D36140D, GROUP_NAME, "count_rust_php_75527cfb5d36140d")]
    #[bench::empty(args = (0usize), setup = setup_rust_75527cfb5d36140d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75527cfb5d36140d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75527cfb5d36140d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75527cfb5d36140d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75527cfb5d36140d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75527cfb5d36140d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75527cfb5d36140d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75527cfb5d36140d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75527cfb5d36140d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75527cfb5d36140d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75527cfb5d36140d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75527cfb5d36140d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75527cfb5d36140d)]
    fn rust_75527cfb5d36140d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75527cfb5d36140d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75527cfb5d36140d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75527CFB5D36140D,
        GROUP_NAME,
        "count_rust_php_75527cfb5d36140d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75527cfb5d36140d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75527cfb5d36140d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75527cfb5d36140d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75527cfb5d36140d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75527cfb5d36140d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75527cfb5d36140d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75527cfb5d36140d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75527cfb5d36140d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75527cfb5d36140d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75527cfb5d36140d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75527cfb5d36140d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75527cfb5d36140d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75527cfb5d36140d)]
    fn reference_75527cfb5d36140d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75527cfb5d36140d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_757d2f78df365846(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_757D2F78DF365846,
        GROUP_NAME,
        "count_pcre_d_d_d_s_757d2f78df365846"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_757d2f78df365846)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_757d2f78df365846)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_757d2f78df365846)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_757d2f78df365846)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_757d2f78df365846)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_757d2f78df365846)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_757d2f78df365846)]
    #[bench::zero_run(args = (7usize), setup = setup_native_757d2f78df365846)]
    #[bench::space_run(args = (8usize), setup = setup_native_757d2f78df365846)]
    #[bench::newline_run(args = (9usize), setup = setup_native_757d2f78df365846)]
    #[bench::alternating(args = (10usize), setup = setup_native_757d2f78df365846)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_757d2f78df365846)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_757d2f78df365846)]
    fn native_757d2f78df365846(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_757d2f78df365846"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_757d2f78df365846(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_757D2F78DF365846,
        GROUP_NAME,
        "count_rust_d_d_d_s_757d2f78df365846"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_757d2f78df365846)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_757d2f78df365846)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_757d2f78df365846)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_757d2f78df365846)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_757d2f78df365846)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_757d2f78df365846)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_757d2f78df365846)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_757d2f78df365846)]
    #[bench::space_run(args = (8usize), setup = setup_rust_757d2f78df365846)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_757d2f78df365846)]
    #[bench::alternating(args = (10usize), setup = setup_rust_757d2f78df365846)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_757d2f78df365846)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_757d2f78df365846)]
    fn rust_757d2f78df365846(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_757d2f78df365846"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_757d2f78df365846(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_757D2F78DF365846,
        GROUP_NAME,
        "count_rust_d_d_d_s_757d2f78df365846"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_757d2f78df365846)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_757d2f78df365846)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_757d2f78df365846)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_757d2f78df365846)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_757d2f78df365846)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_757d2f78df365846)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_757d2f78df365846)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_757d2f78df365846)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_757d2f78df365846)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_757d2f78df365846)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_757d2f78df365846)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_757d2f78df365846)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_757d2f78df365846)]
    fn reference_757d2f78df365846(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_757d2f78df365846"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec3f355fe619e69f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC3F355FE619E69F,
        GROUP_NAME,
        "count_pcre_a_za_z_ec3f355fe619e69f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec3f355fe619e69f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec3f355fe619e69f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec3f355fe619e69f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec3f355fe619e69f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec3f355fe619e69f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec3f355fe619e69f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec3f355fe619e69f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec3f355fe619e69f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec3f355fe619e69f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec3f355fe619e69f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec3f355fe619e69f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec3f355fe619e69f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec3f355fe619e69f)]
    fn native_ec3f355fe619e69f(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec3f355fe619e69f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec3f355fe619e69f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC3F355FE619E69F,
        GROUP_NAME,
        "count_rust_a_za_z_ec3f355fe619e69f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec3f355fe619e69f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec3f355fe619e69f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec3f355fe619e69f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec3f355fe619e69f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec3f355fe619e69f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec3f355fe619e69f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec3f355fe619e69f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec3f355fe619e69f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec3f355fe619e69f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec3f355fe619e69f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec3f355fe619e69f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec3f355fe619e69f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec3f355fe619e69f)]
    fn rust_ec3f355fe619e69f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec3f355fe619e69f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec3f355fe619e69f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC3F355FE619E69F,
        GROUP_NAME,
        "count_rust_a_za_z_ec3f355fe619e69f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec3f355fe619e69f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec3f355fe619e69f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec3f355fe619e69f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec3f355fe619e69f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec3f355fe619e69f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec3f355fe619e69f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec3f355fe619e69f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec3f355fe619e69f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec3f355fe619e69f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec3f355fe619e69f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec3f355fe619e69f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec3f355fe619e69f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec3f355fe619e69f)]
    fn reference_ec3f355fe619e69f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec3f355fe619e69f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a994c81a183a5ce1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A994C81A183A5CE1,
        GROUP_NAME,
        "count_pcre_simple_w_d_a994c81a183a5ce1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a994c81a183a5ce1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a994c81a183a5ce1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a994c81a183a5ce1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a994c81a183a5ce1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a994c81a183a5ce1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a994c81a183a5ce1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a994c81a183a5ce1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a994c81a183a5ce1)]
    #[bench::space_run(args = (8usize), setup = setup_native_a994c81a183a5ce1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a994c81a183a5ce1)]
    #[bench::alternating(args = (10usize), setup = setup_native_a994c81a183a5ce1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a994c81a183a5ce1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a994c81a183a5ce1)]
    fn native_a994c81a183a5ce1(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a994c81a183a5ce1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a994c81a183a5ce1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A994C81A183A5CE1,
        GROUP_NAME,
        "count_rust_simple_w_d_a994c81a183a5ce1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a994c81a183a5ce1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a994c81a183a5ce1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a994c81a183a5ce1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a994c81a183a5ce1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a994c81a183a5ce1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a994c81a183a5ce1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a994c81a183a5ce1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a994c81a183a5ce1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a994c81a183a5ce1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a994c81a183a5ce1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a994c81a183a5ce1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a994c81a183a5ce1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a994c81a183a5ce1)]
    fn rust_a994c81a183a5ce1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a994c81a183a5ce1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a994c81a183a5ce1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A994C81A183A5CE1,
        GROUP_NAME,
        "count_rust_simple_w_d_a994c81a183a5ce1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a994c81a183a5ce1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a994c81a183a5ce1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a994c81a183a5ce1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a994c81a183a5ce1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a994c81a183a5ce1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a994c81a183a5ce1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a994c81a183a5ce1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a994c81a183a5ce1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a994c81a183a5ce1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a994c81a183a5ce1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a994c81a183a5ce1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a994c81a183a5ce1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a994c81a183a5ce1)]
    fn reference_a994c81a183a5ce1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a994c81a183a5ce1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3985fe20bd17cfc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3985FE20BD17CFC4,
        GROUP_NAME,
        "count_pcre_tests_php_3985fe20bd17cfc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3985fe20bd17cfc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3985fe20bd17cfc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3985fe20bd17cfc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3985fe20bd17cfc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3985fe20bd17cfc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3985fe20bd17cfc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3985fe20bd17cfc4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3985fe20bd17cfc4)]
    #[bench::space_run(args = (8usize), setup = setup_native_3985fe20bd17cfc4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3985fe20bd17cfc4)]
    #[bench::alternating(args = (10usize), setup = setup_native_3985fe20bd17cfc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3985fe20bd17cfc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3985fe20bd17cfc4)]
    fn native_3985fe20bd17cfc4(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3985fe20bd17cfc4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3985fe20bd17cfc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3985FE20BD17CFC4,
        GROUP_NAME,
        "count_rust_tests_php_3985fe20bd17cfc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3985fe20bd17cfc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3985fe20bd17cfc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3985fe20bd17cfc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3985fe20bd17cfc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3985fe20bd17cfc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3985fe20bd17cfc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3985fe20bd17cfc4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3985fe20bd17cfc4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3985fe20bd17cfc4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3985fe20bd17cfc4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3985fe20bd17cfc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3985fe20bd17cfc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3985fe20bd17cfc4)]
    fn rust_3985fe20bd17cfc4(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3985fe20bd17cfc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3985fe20bd17cfc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3985FE20BD17CFC4,
        GROUP_NAME,
        "count_rust_tests_php_3985fe20bd17cfc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3985fe20bd17cfc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3985fe20bd17cfc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3985fe20bd17cfc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3985fe20bd17cfc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3985fe20bd17cfc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3985fe20bd17cfc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3985fe20bd17cfc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3985fe20bd17cfc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3985fe20bd17cfc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3985fe20bd17cfc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3985fe20bd17cfc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3985fe20bd17cfc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3985fe20bd17cfc4)]
    fn reference_3985fe20bd17cfc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3985fe20bd17cfc4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52f2715dd72e0a2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52F2715DD72E0A2D,
        GROUP_NAME,
        "count_pcre_net_tools_d_d_52f2715dd72e0a2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52f2715dd72e0a2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52f2715dd72e0a2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52f2715dd72e0a2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52f2715dd72e0a2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52f2715dd72e0a2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52f2715dd72e0a2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52f2715dd72e0a2d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52f2715dd72e0a2d)]
    #[bench::space_run(args = (8usize), setup = setup_native_52f2715dd72e0a2d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52f2715dd72e0a2d)]
    #[bench::alternating(args = (10usize), setup = setup_native_52f2715dd72e0a2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52f2715dd72e0a2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52f2715dd72e0a2d)]
    fn native_52f2715dd72e0a2d(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52f2715dd72e0a2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52f2715dd72e0a2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52F2715DD72E0A2D,
        GROUP_NAME,
        "count_rust_net_tools_d_d_52f2715dd72e0a2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52f2715dd72e0a2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52f2715dd72e0a2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52f2715dd72e0a2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52f2715dd72e0a2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52f2715dd72e0a2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52f2715dd72e0a2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52f2715dd72e0a2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52f2715dd72e0a2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52f2715dd72e0a2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52f2715dd72e0a2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52f2715dd72e0a2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52f2715dd72e0a2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52f2715dd72e0a2d)]
    fn rust_52f2715dd72e0a2d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52f2715dd72e0a2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52f2715dd72e0a2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52F2715DD72E0A2D,
        GROUP_NAME,
        "count_rust_net_tools_d_d_52f2715dd72e0a2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52f2715dd72e0a2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52f2715dd72e0a2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52f2715dd72e0a2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52f2715dd72e0a2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52f2715dd72e0a2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52f2715dd72e0a2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52f2715dd72e0a2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52f2715dd72e0a2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52f2715dd72e0a2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52f2715dd72e0a2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52f2715dd72e0a2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52f2715dd72e0a2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52f2715dd72e0a2d)]
    fn reference_52f2715dd72e0a2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52f2715dd72e0a2d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ebdd457eede0c81a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBDD457EEDE0C81A,
        GROUP_NAME,
        "count_pcre_pattern_ebdd457eede0c81a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ebdd457eede0c81a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ebdd457eede0c81a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ebdd457eede0c81a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ebdd457eede0c81a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ebdd457eede0c81a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ebdd457eede0c81a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ebdd457eede0c81a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ebdd457eede0c81a)]
    #[bench::space_run(args = (8usize), setup = setup_native_ebdd457eede0c81a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ebdd457eede0c81a)]
    #[bench::alternating(args = (10usize), setup = setup_native_ebdd457eede0c81a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ebdd457eede0c81a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ebdd457eede0c81a)]
    fn native_ebdd457eede0c81a(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ebdd457eede0c81a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebdd457eede0c81a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EBDD457EEDE0C81A,
        GROUP_NAME,
        "count_rust_pattern_ebdd457eede0c81a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ebdd457eede0c81a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebdd457eede0c81a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebdd457eede0c81a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebdd457eede0c81a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebdd457eede0c81a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebdd457eede0c81a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebdd457eede0c81a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebdd457eede0c81a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebdd457eede0c81a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebdd457eede0c81a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebdd457eede0c81a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebdd457eede0c81a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebdd457eede0c81a)]
    fn rust_ebdd457eede0c81a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebdd457eede0c81a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebdd457eede0c81a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBDD457EEDE0C81A,
        GROUP_NAME,
        "count_rust_pattern_ebdd457eede0c81a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebdd457eede0c81a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebdd457eede0c81a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebdd457eede0c81a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebdd457eede0c81a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebdd457eede0c81a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebdd457eede0c81a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebdd457eede0c81a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebdd457eede0c81a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebdd457eede0c81a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebdd457eede0c81a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebdd457eede0c81a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebdd457eede0c81a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebdd457eede0c81a)]
    fn reference_ebdd457eede0c81a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebdd457eede0c81a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ac354fe68929c68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1AC354FE68929C68,
        GROUP_NAME,
        "count_pcre_pip_d_d_d_1ac354fe68929c68"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ac354fe68929c68)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ac354fe68929c68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ac354fe68929c68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ac354fe68929c68)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ac354fe68929c68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ac354fe68929c68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ac354fe68929c68)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ac354fe68929c68)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ac354fe68929c68)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ac354fe68929c68)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ac354fe68929c68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ac354fe68929c68)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ac354fe68929c68)]
    fn native_1ac354fe68929c68(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ac354fe68929c68"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ac354fe68929c68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1AC354FE68929C68,
        GROUP_NAME,
        "count_rust_pip_d_d_d_1ac354fe68929c68"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ac354fe68929c68)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ac354fe68929c68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ac354fe68929c68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ac354fe68929c68)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ac354fe68929c68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ac354fe68929c68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ac354fe68929c68)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ac354fe68929c68)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ac354fe68929c68)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ac354fe68929c68)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ac354fe68929c68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ac354fe68929c68)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ac354fe68929c68)]
    fn rust_1ac354fe68929c68(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ac354fe68929c68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ac354fe68929c68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AC354FE68929C68,
        GROUP_NAME,
        "count_rust_pip_d_d_d_1ac354fe68929c68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ac354fe68929c68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ac354fe68929c68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ac354fe68929c68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ac354fe68929c68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ac354fe68929c68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ac354fe68929c68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ac354fe68929c68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ac354fe68929c68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ac354fe68929c68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ac354fe68929c68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ac354fe68929c68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ac354fe68929c68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ac354fe68929c68)]
    fn reference_1ac354fe68929c68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ac354fe68929c68"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62f74bfde057cdc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62F74BFDE057CDC0,
        GROUP_NAME,
        "count_pcre_derivedgeneralcategory_d_d_d_62f74bfde057cdc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62f74bfde057cdc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62f74bfde057cdc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62f74bfde057cdc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62f74bfde057cdc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62f74bfde057cdc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62f74bfde057cdc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62f74bfde057cdc0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62f74bfde057cdc0)]
    #[bench::space_run(args = (8usize), setup = setup_native_62f74bfde057cdc0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62f74bfde057cdc0)]
    #[bench::alternating(args = (10usize), setup = setup_native_62f74bfde057cdc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62f74bfde057cdc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62f74bfde057cdc0)]
    fn native_62f74bfde057cdc0(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62f74bfde057cdc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62f74bfde057cdc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62F74BFDE057CDC0,
        GROUP_NAME,
        "count_rust_derivedgeneralcategory_d_d_d_62f74bfde057cdc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62f74bfde057cdc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62f74bfde057cdc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62f74bfde057cdc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62f74bfde057cdc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62f74bfde057cdc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62f74bfde057cdc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62f74bfde057cdc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62f74bfde057cdc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62f74bfde057cdc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62f74bfde057cdc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62f74bfde057cdc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62f74bfde057cdc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62f74bfde057cdc0)]
    fn rust_62f74bfde057cdc0(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62f74bfde057cdc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62f74bfde057cdc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62F74BFDE057CDC0,
        GROUP_NAME,
        "count_rust_derivedgeneralcategory_d_d_d_62f74bfde057cdc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62f74bfde057cdc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62f74bfde057cdc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62f74bfde057cdc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62f74bfde057cdc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62f74bfde057cdc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62f74bfde057cdc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62f74bfde057cdc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62f74bfde057cdc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62f74bfde057cdc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62f74bfde057cdc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62f74bfde057cdc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62f74bfde057cdc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62f74bfde057cdc0)]
    fn reference_62f74bfde057cdc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62f74bfde057cdc0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fed0d4f516637442(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FED0D4F516637442,
        GROUP_NAME,
        "count_pcre_eastasianwidth_d_d_d_fed0d4f516637442"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fed0d4f516637442)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fed0d4f516637442)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fed0d4f516637442)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fed0d4f516637442)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fed0d4f516637442)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fed0d4f516637442)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fed0d4f516637442)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fed0d4f516637442)]
    #[bench::space_run(args = (8usize), setup = setup_native_fed0d4f516637442)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fed0d4f516637442)]
    #[bench::alternating(args = (10usize), setup = setup_native_fed0d4f516637442)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fed0d4f516637442)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fed0d4f516637442)]
    fn native_fed0d4f516637442(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fed0d4f516637442"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fed0d4f516637442(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FED0D4F516637442,
        GROUP_NAME,
        "count_rust_eastasianwidth_d_d_d_fed0d4f516637442"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fed0d4f516637442)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fed0d4f516637442)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fed0d4f516637442)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fed0d4f516637442)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fed0d4f516637442)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fed0d4f516637442)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fed0d4f516637442)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fed0d4f516637442)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fed0d4f516637442)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fed0d4f516637442)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fed0d4f516637442)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fed0d4f516637442)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fed0d4f516637442)]
    fn rust_fed0d4f516637442(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fed0d4f516637442"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fed0d4f516637442(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FED0D4F516637442,
        GROUP_NAME,
        "count_rust_eastasianwidth_d_d_d_fed0d4f516637442"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fed0d4f516637442)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fed0d4f516637442)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fed0d4f516637442)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fed0d4f516637442)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fed0d4f516637442)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fed0d4f516637442)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fed0d4f516637442)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fed0d4f516637442)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fed0d4f516637442)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fed0d4f516637442)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fed0d4f516637442)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fed0d4f516637442)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fed0d4f516637442)]
    fn reference_fed0d4f516637442(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fed0d4f516637442"
        );
        std::hint::black_box(result)
    }
    fn setup_native_280e429b78092c00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_280E429B78092C00,
        GROUP_NAME,
        "count_pcre_su_d_2_d_280e429b78092c00"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_280e429b78092c00)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_280e429b78092c00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_280e429b78092c00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_280e429b78092c00)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_280e429b78092c00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_280e429b78092c00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_280e429b78092c00)]
    #[bench::zero_run(args = (7usize), setup = setup_native_280e429b78092c00)]
    #[bench::space_run(args = (8usize), setup = setup_native_280e429b78092c00)]
    #[bench::newline_run(args = (9usize), setup = setup_native_280e429b78092c00)]
    #[bench::alternating(args = (10usize), setup = setup_native_280e429b78092c00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_280e429b78092c00)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_280e429b78092c00)]
    fn native_280e429b78092c00(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_280e429b78092c00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_280e429b78092c00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_280E429B78092C00,
        GROUP_NAME,
        "count_rust_su_d_2_d_280e429b78092c00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_280e429b78092c00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_280e429b78092c00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_280e429b78092c00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_280e429b78092c00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_280e429b78092c00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_280e429b78092c00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_280e429b78092c00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_280e429b78092c00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_280e429b78092c00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_280e429b78092c00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_280e429b78092c00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_280e429b78092c00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_280e429b78092c00)]
    fn rust_280e429b78092c00(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_280e429b78092c00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_280e429b78092c00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_280E429B78092C00,
        GROUP_NAME,
        "count_rust_su_d_2_d_280e429b78092c00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_280e429b78092c00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_280e429b78092c00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_280e429b78092c00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_280e429b78092c00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_280e429b78092c00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_280e429b78092c00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_280e429b78092c00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_280e429b78092c00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_280e429b78092c00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_280e429b78092c00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_280e429b78092c00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_280e429b78092c00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_280e429b78092c00)]
    fn reference_280e429b78092c00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_280e429b78092c00"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bcea997aa8408f31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_BCEA997AA8408F31, GROUP_NAME, "count_pcre_s_bcea997aa8408f31")]
    #[bench::empty(args = (0usize), setup = setup_native_bcea997aa8408f31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bcea997aa8408f31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bcea997aa8408f31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bcea997aa8408f31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bcea997aa8408f31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bcea997aa8408f31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bcea997aa8408f31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bcea997aa8408f31)]
    #[bench::space_run(args = (8usize), setup = setup_native_bcea997aa8408f31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bcea997aa8408f31)]
    #[bench::alternating(args = (10usize), setup = setup_native_bcea997aa8408f31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bcea997aa8408f31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bcea997aa8408f31)]
    fn native_bcea997aa8408f31(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bcea997aa8408f31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcea997aa8408f31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BCEA997AA8408F31, GROUP_NAME, "count_rust_s_bcea997aa8408f31")]
    #[bench::empty(args = (0usize), setup = setup_rust_bcea997aa8408f31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcea997aa8408f31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcea997aa8408f31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcea997aa8408f31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcea997aa8408f31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcea997aa8408f31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcea997aa8408f31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcea997aa8408f31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcea997aa8408f31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcea997aa8408f31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcea997aa8408f31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcea997aa8408f31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcea997aa8408f31)]
    fn rust_bcea997aa8408f31(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcea997aa8408f31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcea997aa8408f31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCEA997AA8408F31,
        GROUP_NAME,
        "count_rust_s_bcea997aa8408f31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcea997aa8408f31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcea997aa8408f31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcea997aa8408f31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcea997aa8408f31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcea997aa8408f31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcea997aa8408f31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcea997aa8408f31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcea997aa8408f31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcea997aa8408f31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcea997aa8408f31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcea997aa8408f31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcea997aa8408f31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcea997aa8408f31)]
    fn reference_bcea997aa8408f31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcea997aa8408f31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4192fd3ffa587f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4192FD3FFA587F8,
        GROUP_NAME,
        "count_rust_a_x0d_x0a_x0d_c4192fd3ffa587f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4192fd3ffa587f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4192fd3ffa587f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4192fd3ffa587f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4192fd3ffa587f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4192fd3ffa587f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4192fd3ffa587f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4192fd3ffa587f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4192fd3ffa587f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4192fd3ffa587f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4192fd3ffa587f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4192fd3ffa587f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4192fd3ffa587f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4192fd3ffa587f8)]
    fn rust_c4192fd3ffa587f8(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4192fd3ffa587f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4192fd3ffa587f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4192FD3FFA587F8,
        GROUP_NAME,
        "count_rust_a_x0d_x0a_x0d_c4192fd3ffa587f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4192fd3ffa587f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4192fd3ffa587f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4192fd3ffa587f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4192fd3ffa587f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4192fd3ffa587f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4192fd3ffa587f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4192fd3ffa587f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4192fd3ffa587f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4192fd3ffa587f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4192fd3ffa587f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4192fd3ffa587f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4192fd3ffa587f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4192fd3ffa587f8)]
    fn reference_c4192fd3ffa587f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4192fd3ffa587f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc474c838ff8f080(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC474C838FF8F080,
        GROUP_NAME,
        "count_pcre_i_0_9_dc474c838ff8f080"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc474c838ff8f080)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc474c838ff8f080)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc474c838ff8f080)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc474c838ff8f080)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc474c838ff8f080)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc474c838ff8f080)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc474c838ff8f080)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc474c838ff8f080)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc474c838ff8f080)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc474c838ff8f080)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc474c838ff8f080)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc474c838ff8f080)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc474c838ff8f080)]
    fn native_dc474c838ff8f080(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc474c838ff8f080"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc474c838ff8f080(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DC474C838FF8F080, GROUP_NAME, "count_rust_i_0_9_dc474c838ff8f080")]
    #[bench::empty(args = (0usize), setup = setup_rust_dc474c838ff8f080)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc474c838ff8f080)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc474c838ff8f080)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc474c838ff8f080)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc474c838ff8f080)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc474c838ff8f080)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc474c838ff8f080)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc474c838ff8f080)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc474c838ff8f080)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc474c838ff8f080)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc474c838ff8f080)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc474c838ff8f080)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc474c838ff8f080)]
    fn rust_dc474c838ff8f080(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc474c838ff8f080"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc474c838ff8f080(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC474C838FF8F080,
        GROUP_NAME,
        "count_rust_i_0_9_dc474c838ff8f080"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc474c838ff8f080)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc474c838ff8f080)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc474c838ff8f080)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc474c838ff8f080)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc474c838ff8f080)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc474c838ff8f080)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc474c838ff8f080)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc474c838ff8f080)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc474c838ff8f080)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc474c838ff8f080)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc474c838ff8f080)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc474c838ff8f080)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc474c838ff8f080)]
    fn reference_dc474c838ff8f080(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc474c838ff8f080"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a52222490c9f002(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A52222490C9F002,
        GROUP_NAME,
        "count_pcre_a_za_z_x80_4a52222490c9f002"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a52222490c9f002)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a52222490c9f002)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a52222490c9f002)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a52222490c9f002)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a52222490c9f002)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a52222490c9f002)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a52222490c9f002)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a52222490c9f002)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a52222490c9f002)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a52222490c9f002)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a52222490c9f002)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a52222490c9f002)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a52222490c9f002)]
    fn native_4a52222490c9f002(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a52222490c9f002"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a52222490c9f002(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A52222490C9F002,
        GROUP_NAME,
        "count_rust_a_za_z_x80_4a52222490c9f002"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a52222490c9f002)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a52222490c9f002)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a52222490c9f002)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a52222490c9f002)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a52222490c9f002)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a52222490c9f002)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a52222490c9f002)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a52222490c9f002)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a52222490c9f002)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a52222490c9f002)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a52222490c9f002)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a52222490c9f002)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a52222490c9f002)]
    fn rust_4a52222490c9f002(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a52222490c9f002"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a52222490c9f002(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A52222490C9F002,
        GROUP_NAME,
        "count_rust_a_za_z_x80_4a52222490c9f002"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a52222490c9f002)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a52222490c9f002)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a52222490c9f002)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a52222490c9f002)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a52222490c9f002)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a52222490c9f002)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a52222490c9f002)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a52222490c9f002)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a52222490c9f002)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a52222490c9f002)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a52222490c9f002)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a52222490c9f002)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a52222490c9f002)]
    fn reference_4a52222490c9f002(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a52222490c9f002"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e638806fa964dd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E638806FA964DD3,
        GROUP_NAME,
        "count_pcre_item_5e638806fa964dd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e638806fa964dd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e638806fa964dd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e638806fa964dd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e638806fa964dd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e638806fa964dd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e638806fa964dd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e638806fa964dd3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e638806fa964dd3)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e638806fa964dd3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e638806fa964dd3)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e638806fa964dd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e638806fa964dd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e638806fa964dd3)]
    fn native_5e638806fa964dd3(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e638806fa964dd3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e638806fa964dd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5E638806FA964DD3, GROUP_NAME, "count_rust_item_5e638806fa964dd3")]
    #[bench::empty(args = (0usize), setup = setup_rust_5e638806fa964dd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e638806fa964dd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e638806fa964dd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e638806fa964dd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e638806fa964dd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e638806fa964dd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e638806fa964dd3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e638806fa964dd3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e638806fa964dd3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e638806fa964dd3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e638806fa964dd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e638806fa964dd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e638806fa964dd3)]
    fn rust_5e638806fa964dd3(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e638806fa964dd3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e638806fa964dd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E638806FA964DD3,
        GROUP_NAME,
        "count_rust_item_5e638806fa964dd3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e638806fa964dd3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e638806fa964dd3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e638806fa964dd3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e638806fa964dd3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e638806fa964dd3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e638806fa964dd3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e638806fa964dd3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e638806fa964dd3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e638806fa964dd3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e638806fa964dd3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e638806fa964dd3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e638806fa964dd3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e638806fa964dd3)]
    fn reference_5e638806fa964dd3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e638806fa964dd3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a603c51032af042b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A603C51032AF042B,
        GROUP_NAME,
        "count_pcre_pattern_a603c51032af042b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a603c51032af042b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a603c51032af042b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a603c51032af042b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a603c51032af042b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a603c51032af042b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a603c51032af042b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a603c51032af042b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a603c51032af042b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a603c51032af042b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a603c51032af042b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a603c51032af042b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a603c51032af042b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a603c51032af042b)]
    fn native_a603c51032af042b(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a603c51032af042b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a603c51032af042b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A603C51032AF042B,
        GROUP_NAME,
        "count_rust_pattern_a603c51032af042b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a603c51032af042b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a603c51032af042b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a603c51032af042b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a603c51032af042b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a603c51032af042b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a603c51032af042b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a603c51032af042b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a603c51032af042b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a603c51032af042b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a603c51032af042b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a603c51032af042b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a603c51032af042b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a603c51032af042b)]
    fn rust_a603c51032af042b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a603c51032af042b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a603c51032af042b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A603C51032AF042B,
        GROUP_NAME,
        "count_rust_pattern_a603c51032af042b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a603c51032af042b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a603c51032af042b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a603c51032af042b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a603c51032af042b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a603c51032af042b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a603c51032af042b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a603c51032af042b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a603c51032af042b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a603c51032af042b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a603c51032af042b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a603c51032af042b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a603c51032af042b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a603c51032af042b)]
    fn reference_a603c51032af042b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a603c51032af042b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac314bca06ec51fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC314BCA06EC51FE,
        GROUP_NAME,
        "count_pcre_no_s_ac314bca06ec51fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac314bca06ec51fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac314bca06ec51fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac314bca06ec51fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac314bca06ec51fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac314bca06ec51fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac314bca06ec51fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac314bca06ec51fe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac314bca06ec51fe)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac314bca06ec51fe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac314bca06ec51fe)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac314bca06ec51fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac314bca06ec51fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac314bca06ec51fe)]
    fn native_ac314bca06ec51fe(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac314bca06ec51fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac314bca06ec51fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AC314BCA06EC51FE, GROUP_NAME, "count_rust_no_s_ac314bca06ec51fe")]
    #[bench::empty(args = (0usize), setup = setup_rust_ac314bca06ec51fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac314bca06ec51fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac314bca06ec51fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac314bca06ec51fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac314bca06ec51fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac314bca06ec51fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac314bca06ec51fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac314bca06ec51fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac314bca06ec51fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac314bca06ec51fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac314bca06ec51fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac314bca06ec51fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac314bca06ec51fe)]
    fn rust_ac314bca06ec51fe(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac314bca06ec51fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac314bca06ec51fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC314BCA06EC51FE,
        GROUP_NAME,
        "count_rust_no_s_ac314bca06ec51fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac314bca06ec51fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac314bca06ec51fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac314bca06ec51fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac314bca06ec51fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac314bca06ec51fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac314bca06ec51fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac314bca06ec51fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac314bca06ec51fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac314bca06ec51fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac314bca06ec51fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac314bca06ec51fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac314bca06ec51fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac314bca06ec51fe)]
    fn reference_ac314bca06ec51fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac314bca06ec51fe"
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
                criterion::BenchmarkId::new(NATIVE_726736FC2F715721.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_726736fc2f715721(regime);
                    bencher.iter(|| native_726736fc2f715721(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_726736FC2F715721.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_726736fc2f715721(regime);
                    bencher.iter(|| rust_726736fc2f715721(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_726736FC2F715721.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_726736fc2f715721(regime);
                    bencher.iter(|| reference_726736fc2f715721(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E1CC4AD8697890B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1cc4ad8697890b2(regime);
                    bencher.iter(|| native_e1cc4ad8697890b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1CC4AD8697890B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1cc4ad8697890b2(regime);
                    bencher.iter(|| rust_e1cc4ad8697890b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1CC4AD8697890B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1cc4ad8697890b2(regime);
                    bencher.iter(|| reference_e1cc4ad8697890b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA01D7596F2807A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba01d7596f2807a0(regime);
                    bencher.iter(|| native_ba01d7596f2807a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA01D7596F2807A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba01d7596f2807a0(regime);
                    bencher.iter(|| rust_ba01d7596f2807a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA01D7596F2807A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba01d7596f2807a0(regime);
                    bencher.iter(|| reference_ba01d7596f2807a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_069ABED2945FC17D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_069abed2945fc17d(regime);
                    bencher.iter(|| native_069abed2945fc17d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_069ABED2945FC17D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_069abed2945fc17d(regime);
                    bencher.iter(|| rust_069abed2945fc17d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_069ABED2945FC17D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_069abed2945fc17d(regime);
                    bencher.iter(|| reference_069abed2945fc17d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1976F7AC2B7FD617.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1976f7ac2b7fd617(regime);
                    bencher.iter(|| native_1976f7ac2b7fd617(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1976F7AC2B7FD617.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1976f7ac2b7fd617(regime);
                    bencher.iter(|| rust_1976f7ac2b7fd617(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1976F7AC2B7FD617.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1976f7ac2b7fd617(regime);
                    bencher.iter(|| reference_1976f7ac2b7fd617(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2008EDAFFB756F70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2008edaffb756f70(regime);
                    bencher.iter(|| rust_2008edaffb756f70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2008EDAFFB756F70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2008edaffb756f70(regime);
                    bencher.iter(|| reference_2008edaffb756f70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_39AE0F91F935D561.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_39ae0f91f935d561(regime);
                    bencher.iter(|| native_39ae0f91f935d561(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39AE0F91F935D561.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39ae0f91f935d561(regime);
                    bencher.iter(|| rust_39ae0f91f935d561(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39AE0F91F935D561.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39ae0f91f935d561(regime);
                    bencher.iter(|| reference_39ae0f91f935d561(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63DC4E1E36C60DE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63dc4e1e36c60de5(regime);
                    bencher.iter(|| rust_63dc4e1e36c60de5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63DC4E1E36C60DE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63dc4e1e36c60de5(regime);
                    bencher.iter(|| reference_63dc4e1e36c60de5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C8F1CC137EA0571.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c8f1cc137ea0571(regime);
                    bencher.iter(|| native_7c8f1cc137ea0571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C8F1CC137EA0571.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c8f1cc137ea0571(regime);
                    bencher.iter(|| rust_7c8f1cc137ea0571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C8F1CC137EA0571.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c8f1cc137ea0571(regime);
                    bencher.iter(|| reference_7c8f1cc137ea0571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA7365DCE7F4F3C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da7365dce7f4f3c4(regime);
                    bencher.iter(|| rust_da7365dce7f4f3c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA7365DCE7F4F3C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da7365dce7f4f3c4(regime);
                    bencher.iter(|| reference_da7365dce7f4f3c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CA11083EA54C6BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ca11083ea54c6bf(regime);
                    bencher.iter(|| rust_5ca11083ea54c6bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CA11083EA54C6BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ca11083ea54c6bf(regime);
                    bencher.iter(|| reference_5ca11083ea54c6bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_21E394D3661F61BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_21e394d3661f61bf(regime);
                    bencher.iter(|| native_21e394d3661f61bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21E394D3661F61BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21e394d3661f61bf(regime);
                    bencher.iter(|| rust_21e394d3661f61bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21E394D3661F61BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21e394d3661f61bf(regime);
                    bencher.iter(|| reference_21e394d3661f61bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD4920DBCEA2DF4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd4920dbcea2df4e(regime);
                    bencher.iter(|| rust_dd4920dbcea2df4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD4920DBCEA2DF4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd4920dbcea2df4e(regime);
                    bencher.iter(|| reference_dd4920dbcea2df4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1042AF121FF3D0AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1042af121ff3d0ac(regime);
                    bencher.iter(|| native_1042af121ff3d0ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1042AF121FF3D0AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1042af121ff3d0ac(regime);
                    bencher.iter(|| rust_1042af121ff3d0ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1042AF121FF3D0AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1042af121ff3d0ac(regime);
                    bencher.iter(|| reference_1042af121ff3d0ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75527CFB5D36140D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75527cfb5d36140d(regime);
                    bencher.iter(|| native_75527cfb5d36140d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75527CFB5D36140D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75527cfb5d36140d(regime);
                    bencher.iter(|| rust_75527cfb5d36140d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75527CFB5D36140D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75527cfb5d36140d(regime);
                    bencher.iter(|| reference_75527cfb5d36140d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_757D2F78DF365846.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_757d2f78df365846(regime);
                    bencher.iter(|| native_757d2f78df365846(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_757D2F78DF365846.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_757d2f78df365846(regime);
                    bencher.iter(|| rust_757d2f78df365846(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_757D2F78DF365846.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_757d2f78df365846(regime);
                    bencher.iter(|| reference_757d2f78df365846(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC3F355FE619E69F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec3f355fe619e69f(regime);
                    bencher.iter(|| native_ec3f355fe619e69f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC3F355FE619E69F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec3f355fe619e69f(regime);
                    bencher.iter(|| rust_ec3f355fe619e69f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC3F355FE619E69F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec3f355fe619e69f(regime);
                    bencher.iter(|| reference_ec3f355fe619e69f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A994C81A183A5CE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a994c81a183a5ce1(regime);
                    bencher.iter(|| native_a994c81a183a5ce1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A994C81A183A5CE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a994c81a183a5ce1(regime);
                    bencher.iter(|| rust_a994c81a183a5ce1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A994C81A183A5CE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a994c81a183a5ce1(regime);
                    bencher.iter(|| reference_a994c81a183a5ce1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3985FE20BD17CFC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3985fe20bd17cfc4(regime);
                    bencher.iter(|| native_3985fe20bd17cfc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3985FE20BD17CFC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3985fe20bd17cfc4(regime);
                    bencher.iter(|| rust_3985fe20bd17cfc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3985FE20BD17CFC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3985fe20bd17cfc4(regime);
                    bencher.iter(|| reference_3985fe20bd17cfc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52F2715DD72E0A2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52f2715dd72e0a2d(regime);
                    bencher.iter(|| native_52f2715dd72e0a2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52F2715DD72E0A2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52f2715dd72e0a2d(regime);
                    bencher.iter(|| rust_52f2715dd72e0a2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52F2715DD72E0A2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52f2715dd72e0a2d(regime);
                    bencher.iter(|| reference_52f2715dd72e0a2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EBDD457EEDE0C81A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ebdd457eede0c81a(regime);
                    bencher.iter(|| native_ebdd457eede0c81a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBDD457EEDE0C81A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebdd457eede0c81a(regime);
                    bencher.iter(|| rust_ebdd457eede0c81a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBDD457EEDE0C81A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebdd457eede0c81a(regime);
                    bencher.iter(|| reference_ebdd457eede0c81a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1AC354FE68929C68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ac354fe68929c68(regime);
                    bencher.iter(|| native_1ac354fe68929c68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1AC354FE68929C68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ac354fe68929c68(regime);
                    bencher.iter(|| rust_1ac354fe68929c68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AC354FE68929C68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ac354fe68929c68(regime);
                    bencher.iter(|| reference_1ac354fe68929c68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62F74BFDE057CDC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62f74bfde057cdc0(regime);
                    bencher.iter(|| native_62f74bfde057cdc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62F74BFDE057CDC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62f74bfde057cdc0(regime);
                    bencher.iter(|| rust_62f74bfde057cdc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62F74BFDE057CDC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62f74bfde057cdc0(regime);
                    bencher.iter(|| reference_62f74bfde057cdc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FED0D4F516637442.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fed0d4f516637442(regime);
                    bencher.iter(|| native_fed0d4f516637442(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FED0D4F516637442.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fed0d4f516637442(regime);
                    bencher.iter(|| rust_fed0d4f516637442(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FED0D4F516637442.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fed0d4f516637442(regime);
                    bencher.iter(|| reference_fed0d4f516637442(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_280E429B78092C00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_280e429b78092c00(regime);
                    bencher.iter(|| native_280e429b78092c00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_280E429B78092C00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_280e429b78092c00(regime);
                    bencher.iter(|| rust_280e429b78092c00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_280E429B78092C00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_280e429b78092c00(regime);
                    bencher.iter(|| reference_280e429b78092c00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BCEA997AA8408F31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bcea997aa8408f31(regime);
                    bencher.iter(|| native_bcea997aa8408f31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCEA997AA8408F31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcea997aa8408f31(regime);
                    bencher.iter(|| rust_bcea997aa8408f31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCEA997AA8408F31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcea997aa8408f31(regime);
                    bencher.iter(|| reference_bcea997aa8408f31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4192FD3FFA587F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4192fd3ffa587f8(regime);
                    bencher.iter(|| rust_c4192fd3ffa587f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4192FD3FFA587F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4192fd3ffa587f8(regime);
                    bencher.iter(|| reference_c4192fd3ffa587f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC474C838FF8F080.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc474c838ff8f080(regime);
                    bencher.iter(|| native_dc474c838ff8f080(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC474C838FF8F080.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc474c838ff8f080(regime);
                    bencher.iter(|| rust_dc474c838ff8f080(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC474C838FF8F080.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc474c838ff8f080(regime);
                    bencher.iter(|| reference_dc474c838ff8f080(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A52222490C9F002.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a52222490c9f002(regime);
                    bencher.iter(|| native_4a52222490c9f002(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A52222490C9F002.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a52222490c9f002(regime);
                    bencher.iter(|| rust_4a52222490c9f002(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A52222490C9F002.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a52222490c9f002(regime);
                    bencher.iter(|| reference_4a52222490c9f002(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E638806FA964DD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e638806fa964dd3(regime);
                    bencher.iter(|| native_5e638806fa964dd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E638806FA964DD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e638806fa964dd3(regime);
                    bencher.iter(|| rust_5e638806fa964dd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E638806FA964DD3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e638806fa964dd3(regime);
                    bencher.iter(|| reference_5e638806fa964dd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A603C51032AF042B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a603c51032af042b(regime);
                    bencher.iter(|| native_a603c51032af042b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A603C51032AF042B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a603c51032af042b(regime);
                    bencher.iter(|| rust_a603c51032af042b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A603C51032AF042B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a603c51032af042b(regime);
                    bencher.iter(|| reference_a603c51032af042b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC314BCA06EC51FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac314bca06ec51fe(regime);
                    bencher.iter(|| native_ac314bca06ec51fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC314BCA06EC51FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac314bca06ec51fe(regime);
                    bencher.iter(|| rust_ac314bca06ec51fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC314BCA06EC51FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac314bca06ec51fe(regime);
                    bencher.iter(|| reference_ac314bca06ec51fe(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_726736FC2F715721 , RUST_726736FC2F715721 , REFERENCE_726736FC2F715721 , NATIVE_E1CC4AD8697890B2 , RUST_E1CC4AD8697890B2 , REFERENCE_E1CC4AD8697890B2 , NATIVE_BA01D7596F2807A0 , RUST_BA01D7596F2807A0 , REFERENCE_BA01D7596F2807A0 , NATIVE_069ABED2945FC17D , RUST_069ABED2945FC17D , REFERENCE_069ABED2945FC17D , NATIVE_1976F7AC2B7FD617 , RUST_1976F7AC2B7FD617 , REFERENCE_1976F7AC2B7FD617 , RUST_2008EDAFFB756F70 , REFERENCE_2008EDAFFB756F70 , NATIVE_39AE0F91F935D561 , RUST_39AE0F91F935D561 , REFERENCE_39AE0F91F935D561 , RUST_63DC4E1E36C60DE5 , REFERENCE_63DC4E1E36C60DE5 , NATIVE_7C8F1CC137EA0571 , RUST_7C8F1CC137EA0571 , REFERENCE_7C8F1CC137EA0571 , RUST_DA7365DCE7F4F3C4 , REFERENCE_DA7365DCE7F4F3C4 , RUST_5CA11083EA54C6BF , REFERENCE_5CA11083EA54C6BF , NATIVE_21E394D3661F61BF , RUST_21E394D3661F61BF , REFERENCE_21E394D3661F61BF , RUST_DD4920DBCEA2DF4E , REFERENCE_DD4920DBCEA2DF4E , NATIVE_1042AF121FF3D0AC , RUST_1042AF121FF3D0AC , REFERENCE_1042AF121FF3D0AC , NATIVE_75527CFB5D36140D , RUST_75527CFB5D36140D , REFERENCE_75527CFB5D36140D , NATIVE_757D2F78DF365846 , RUST_757D2F78DF365846 , REFERENCE_757D2F78DF365846 , NATIVE_EC3F355FE619E69F , RUST_EC3F355FE619E69F , REFERENCE_EC3F355FE619E69F , NATIVE_A994C81A183A5CE1 , RUST_A994C81A183A5CE1 , REFERENCE_A994C81A183A5CE1 , NATIVE_3985FE20BD17CFC4 , RUST_3985FE20BD17CFC4 , REFERENCE_3985FE20BD17CFC4 , NATIVE_52F2715DD72E0A2D , RUST_52F2715DD72E0A2D , REFERENCE_52F2715DD72E0A2D , NATIVE_EBDD457EEDE0C81A , RUST_EBDD457EEDE0C81A , REFERENCE_EBDD457EEDE0C81A , NATIVE_1AC354FE68929C68 , RUST_1AC354FE68929C68 , REFERENCE_1AC354FE68929C68 , NATIVE_62F74BFDE057CDC0 , RUST_62F74BFDE057CDC0 , REFERENCE_62F74BFDE057CDC0 , NATIVE_FED0D4F516637442 , RUST_FED0D4F516637442 , REFERENCE_FED0D4F516637442 , NATIVE_280E429B78092C00 , RUST_280E429B78092C00 , REFERENCE_280E429B78092C00 , NATIVE_BCEA997AA8408F31 , RUST_BCEA997AA8408F31 , REFERENCE_BCEA997AA8408F31 , RUST_C4192FD3FFA587F8 , REFERENCE_C4192FD3FFA587F8 , NATIVE_DC474C838FF8F080 , RUST_DC474C838FF8F080 , REFERENCE_DC474C838FF8F080 , NATIVE_4A52222490C9F002 , RUST_4A52222490C9F002 , REFERENCE_4A52222490C9F002 , NATIVE_5E638806FA964DD3 , RUST_5E638806FA964DD3 , REFERENCE_5E638806FA964DD3 , NATIVE_A603C51032AF042B , RUST_A603C51032AF042B , REFERENCE_A603C51032AF042B , NATIVE_AC314BCA06EC51FE , RUST_AC314BCA06EC51FE , REFERENCE_AC314BCA06EC51FE] , } , } ,);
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
