//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_017";
regexity::regex!(
    Native0,
    "\\A ([^\\x00-\\x1F\\x7F:]+) : [\\x09\\x20]* ([^\\x0D\\x0A]*)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\A ([^\\x00-\\x1F\\x7F:]+) : [\\x09\\x20]* ([^\\x0D\\x0A]*)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^\\[([\\w.-]+)\\]\\s*$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^\\[([\\w.-]+)\\]\\s*$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^drop(.+)columns?_?from(.+)table$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^drop(.+)columns?_?from(.+)table$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^add(.+)columns?_?to(.+)table$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^add(.+)columns?_?to(.+)table$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^ (\\d+) \\.? \\z", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^ (\\d+) \\.? \\z", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\Aheight=(?<height>\\d{3,4})\\z", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\Aheight=(?<height>\\d{3,4})\\z", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^SQLSTATE\\[(\\w{5})\\]", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^SQLSTATE\\[(\\w{5})\\]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^##(.{16})##", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^##(.{16})##", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^<(?<pri>\\d{1,3})>\\d\\d{0,2}\\s", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^<(?<pri>\\d{1,3})>\\d\\d{0,2}\\s", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^\\[(?P<segment>.*?)\\](?P<extra>.*)$",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^\\[(?P<segment>.*?)\\](?P<extra>.*)$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^%# BEGIN BPS TAGGED BLOCK \\{\\{\\{(.*?)%# END BPS TAGGED BLOCK \\}\\}\\}",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^%# BEGIN BPS TAGGED BLOCK \\{\\{\\{(.*?)%# END BPS TAGGED BLOCK \\}\\}\\}",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^# BEGIN BPS TAGGED BLOCK \\{\\{\\{(.*?)# END BPS TAGGED BLOCK \\}\\}\\}",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^# BEGIN BPS TAGGED BLOCK \\{\\{\\{(.*?)# END BPS TAGGED BLOCK \\}\\}\\}",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^Unable to create sub named \"(.*?)::\"",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^Unable to create sub named \"(.*?)::\"",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^# COPYRIGHT AND LICENSE(.*?)\\n.*",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^# COPYRIGHT AND LICENSE(.*?)\\n.*", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^=head1 (.*)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^=head1 (.*)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^https:\\/\\/([^\\/]*)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^https:\\/\\/([^\\/]*)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^http://search\\.mcpan\\.org/CPAN/(.*)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^http://search\\.mcpan\\.org/CPAN/(.*)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^http://http\\.debian\\.net/debian/(.*)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^http://http\\.debian\\.net/debian/(.*)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^author (.*)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^author (.*)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^5\\.5\\.5-(.*)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^5\\.5\\.5-(.*)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^ftp://ftp\\.cpan\\.org/pub/CPAN(.*)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^ftp://ftp\\.cpan\\.org/pub/CPAN(.*)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^Protocols: (.*)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^Protocols: (.*)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^-LIBPATH:(.*)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^-LIBPATH:(.*)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^=head2 (.*)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^=head2 (.*)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^git://anonscm\\.debian\\.org/users/(.*)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^git://anonscm\\.debian\\.org/users/(.*)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\Abadge:(.*)\\z", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\Abadge:(.*)\\z", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^I run bundle(.*)$", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^I run bundle(.*)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^I run gem(.*)$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^I run gem(.*)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\Abefore:(.*)\\z", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\Abefore:(.*)\\z", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^language\\.(.*)$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^language\\.(.*)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\Acreated:@(.*)\\z", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\Acreated:@(.*)\\z", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^I run jekyll(.*)$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^I run jekyll(.*)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6949usize,
        id: "9c20e4a7473da7d8",
        pattern: "\\A ([^\\x00-\\x1F\\x7F:]+) : [\\x09\\x20]* ([^\\x0D\\x0A]*)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tiny.pm",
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
        index: 11898usize,
        id: "a1c43ac5b7725150",
        pattern: "^\\[([\\w.-]+)\\]\\s*$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/network_device/config.rb",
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
        index: 12481usize,
        id: "1dafe96fdde351de",
        pattern: "^drop(.+)columns?_?from(.+)table$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/controllers/MigrateController.php",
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
        index: 12372usize,
        id: "e2f0f5746a438383",
        pattern: "^add(.+)columns?_?to(.+)table$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/controllers/MigrateController.php",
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
        index: 8584usize,
        id: "5452754669ad4160",
        pattern: "^ (\\d+) \\.? \\z",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/lib/Mail/SpamAssassin/NetSet.pm",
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
        index: 7215usize,
        id: "bb7409a6e3762abc",
        pattern: "\\Aheight=(?<height>\\d{3,4})\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/livecodes_tag.rb",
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
        index: 10850usize,
        id: "001d03e2b7c51d83",
        pattern: "^SQLSTATE\\[(\\w{5})\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Database/Connection.php",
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
        index: 8667usize,
        id: "092f86bcbc46eadd",
        pattern: "^##(.{16})##",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube.php",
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
        index: 10570usize,
        id: "dd85dcbcfe77ed27",
        pattern: "^<(?<pri>\\d{1,3})>\\d\\d{0,2}\\s",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/plugin/parser_syslog.rb",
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
        index: 11894usize,
        id: "22ca57a52d06cdb7",
        pattern: "^\\[(?P<segment>.*?)\\](?P<extra>.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/DomCrawler/FormFieldRegistry.php",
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
        index: 8704usize,
        id: "08be70f90c2311b5",
        pattern: "^%# BEGIN BPS TAGGED BLOCK \\{\\{\\{(.*?)%# END BPS TAGGED BLOCK \\}\\}\\}",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/devel/tools/license_tag",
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
        index: 8640usize,
        id: "383ae7de0a80fb01",
        pattern: "^# BEGIN BPS TAGGED BLOCK \\{\\{\\{(.*?)# END BPS TAGGED BLOCK \\}\\}\\}",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/devel/tools/license_tag",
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
        index: 10873usize,
        id: "7b8f35e24b55ef4e",
        pattern: "^Unable to create sub named \"(.*?)::\"",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Exporter/Heavy.pm",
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
        index: 8642usize,
        id: "7ea95bef7ab3be25",
        pattern: "^# COPYRIGHT AND LICENSE(.*?)\\n.*",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/devel/tools/license_tag",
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
        index: 10611usize,
        id: "33a1f4e47be52dd8",
        pattern: "^=head1 (.*)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/pod/buildtoc",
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
        index: 12616usize,
        id: "44666fe2259b0582",
        pattern: "^https:\\/\\/([^\\/]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/ComplexTypeTool.php",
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
        index: 12595usize,
        id: "52b3b9b6ed13e779",
        pattern: "^http://search\\.mcpan\\.org/CPAN/(.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12592usize,
        id: "9332df85c2d6a2d7",
        pattern: "^http://http\\.debian\\.net/debian/(.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12389usize,
        id: "95be67f90bad32e9",
        pattern: "^author (.*)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN/Log.pm",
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
        index: 10526usize,
        id: "98f1eb607a258962",
        pattern: "^5\\.5\\.5-(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wpdb.php",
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
        index: 12523usize,
        id: "a76e4d5f75917103",
        pattern: "^ftp://ftp\\.cpan\\.org/pub/CPAN(.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 10834usize,
        id: "b04ad8dc36ed511f",
        pattern: "^Protocols: (.*)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tinyish/Curl.pm",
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
        index: 10353usize,
        id: "e0cbb8f33da33e2d",
        pattern: "^-LIBPATH:(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/compat/vcbuild/scripts/clink.pl",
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
        index: 10613usize,
        id: "f4368d71a3c4daff",
        pattern: "^=head2 (.*)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/pod/buildtoc",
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
        index: 12537usize,
        id: "f4f8d5be28c9d678",
        pattern: "^git://anonscm\\.debian\\.org/users/(.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 7206usize,
        id: "11cb2161f0fe186c",
        pattern: "\\Abadge:(.*)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 10762usize,
        id: "183b11a521c17d54",
        pattern: "^I run bundle(.*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10763usize,
        id: "20b99af464e0bd4f",
        pattern: "^I run gem(.*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 7207usize,
        id: "5caa9a7d0cf3bcb8",
        pattern: "\\Abefore:(.*)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 12689usize,
        id: "a1d48fe04f27c3c6",
        pattern: "^language\\.(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/language/src/Config/LanguageConfigCollectionNameTrait.php",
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
        index: 7210usize,
        id: "a24fb89e4b1c7365",
        pattern: "\\Acreated:@(.*)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 10764usize,
        id: "b6dbe833fa242e6b",
        pattern: "^I run jekyll(.*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
    fn setup_rust_9c20e4a7473da7d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C20E4A7473DA7D8,
        GROUP_NAME,
        "count_rust_a_x00_x1f_x7f_9c20e4a7473da7d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c20e4a7473da7d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c20e4a7473da7d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c20e4a7473da7d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c20e4a7473da7d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c20e4a7473da7d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c20e4a7473da7d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c20e4a7473da7d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c20e4a7473da7d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c20e4a7473da7d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c20e4a7473da7d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c20e4a7473da7d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c20e4a7473da7d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c20e4a7473da7d8)]
    fn rust_9c20e4a7473da7d8(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c20e4a7473da7d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c20e4a7473da7d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C20E4A7473DA7D8,
        GROUP_NAME,
        "count_rust_a_x00_x1f_x7f_9c20e4a7473da7d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c20e4a7473da7d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c20e4a7473da7d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c20e4a7473da7d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c20e4a7473da7d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c20e4a7473da7d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c20e4a7473da7d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c20e4a7473da7d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c20e4a7473da7d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c20e4a7473da7d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c20e4a7473da7d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c20e4a7473da7d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c20e4a7473da7d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c20e4a7473da7d8)]
    fn reference_9c20e4a7473da7d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c20e4a7473da7d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1c43ac5b7725150(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A1C43AC5B7725150, GROUP_NAME, "count_pcre_w_s_a1c43ac5b7725150")]
    #[bench::empty(args = (0usize), setup = setup_native_a1c43ac5b7725150)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1c43ac5b7725150)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1c43ac5b7725150)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1c43ac5b7725150)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1c43ac5b7725150)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1c43ac5b7725150)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1c43ac5b7725150)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1c43ac5b7725150)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1c43ac5b7725150)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1c43ac5b7725150)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1c43ac5b7725150)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1c43ac5b7725150)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1c43ac5b7725150)]
    fn native_a1c43ac5b7725150(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1c43ac5b7725150"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1c43ac5b7725150(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A1C43AC5B7725150, GROUP_NAME, "count_rust_w_s_a1c43ac5b7725150")]
    #[bench::empty(args = (0usize), setup = setup_rust_a1c43ac5b7725150)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1c43ac5b7725150)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1c43ac5b7725150)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1c43ac5b7725150)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1c43ac5b7725150)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1c43ac5b7725150)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1c43ac5b7725150)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1c43ac5b7725150)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1c43ac5b7725150)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1c43ac5b7725150)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1c43ac5b7725150)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1c43ac5b7725150)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1c43ac5b7725150)]
    fn rust_a1c43ac5b7725150(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1c43ac5b7725150"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1c43ac5b7725150(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1C43AC5B7725150,
        GROUP_NAME,
        "count_rust_w_s_a1c43ac5b7725150"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1c43ac5b7725150)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1c43ac5b7725150)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1c43ac5b7725150)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1c43ac5b7725150)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1c43ac5b7725150)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1c43ac5b7725150)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1c43ac5b7725150)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1c43ac5b7725150)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1c43ac5b7725150)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1c43ac5b7725150)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1c43ac5b7725150)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1c43ac5b7725150)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1c43ac5b7725150)]
    fn reference_a1c43ac5b7725150(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1c43ac5b7725150"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1dafe96fdde351de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1DAFE96FDDE351DE,
        GROUP_NAME,
        "count_pcre_drop_columns_from_table_1dafe96fdde351de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1dafe96fdde351de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1dafe96fdde351de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1dafe96fdde351de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1dafe96fdde351de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1dafe96fdde351de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1dafe96fdde351de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1dafe96fdde351de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1dafe96fdde351de)]
    #[bench::space_run(args = (8usize), setup = setup_native_1dafe96fdde351de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1dafe96fdde351de)]
    #[bench::alternating(args = (10usize), setup = setup_native_1dafe96fdde351de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1dafe96fdde351de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1dafe96fdde351de)]
    fn native_1dafe96fdde351de(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1dafe96fdde351de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1dafe96fdde351de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1DAFE96FDDE351DE,
        GROUP_NAME,
        "count_rust_drop_columns_from_table_1dafe96fdde351de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1dafe96fdde351de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1dafe96fdde351de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1dafe96fdde351de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1dafe96fdde351de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1dafe96fdde351de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1dafe96fdde351de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1dafe96fdde351de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1dafe96fdde351de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1dafe96fdde351de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1dafe96fdde351de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1dafe96fdde351de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1dafe96fdde351de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1dafe96fdde351de)]
    fn rust_1dafe96fdde351de(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1dafe96fdde351de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1dafe96fdde351de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DAFE96FDDE351DE,
        GROUP_NAME,
        "count_rust_drop_columns_from_table_1dafe96fdde351de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1dafe96fdde351de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1dafe96fdde351de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1dafe96fdde351de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1dafe96fdde351de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1dafe96fdde351de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1dafe96fdde351de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1dafe96fdde351de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1dafe96fdde351de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1dafe96fdde351de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1dafe96fdde351de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1dafe96fdde351de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1dafe96fdde351de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1dafe96fdde351de)]
    fn reference_1dafe96fdde351de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1dafe96fdde351de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2f0f5746a438383(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2F0F5746A438383,
        GROUP_NAME,
        "count_pcre_add_columns_to_table_e2f0f5746a438383"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2f0f5746a438383)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2f0f5746a438383)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2f0f5746a438383)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2f0f5746a438383)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2f0f5746a438383)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2f0f5746a438383)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2f0f5746a438383)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2f0f5746a438383)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2f0f5746a438383)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2f0f5746a438383)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2f0f5746a438383)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2f0f5746a438383)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2f0f5746a438383)]
    fn native_e2f0f5746a438383(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2f0f5746a438383"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2f0f5746a438383(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2F0F5746A438383,
        GROUP_NAME,
        "count_rust_add_columns_to_table_e2f0f5746a438383"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2f0f5746a438383)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2f0f5746a438383)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2f0f5746a438383)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2f0f5746a438383)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2f0f5746a438383)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2f0f5746a438383)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2f0f5746a438383)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2f0f5746a438383)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2f0f5746a438383)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2f0f5746a438383)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2f0f5746a438383)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2f0f5746a438383)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2f0f5746a438383)]
    fn rust_e2f0f5746a438383(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2f0f5746a438383"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2f0f5746a438383(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2F0F5746A438383,
        GROUP_NAME,
        "count_rust_add_columns_to_table_e2f0f5746a438383"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2f0f5746a438383)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2f0f5746a438383)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2f0f5746a438383)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2f0f5746a438383)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2f0f5746a438383)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2f0f5746a438383)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2f0f5746a438383)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2f0f5746a438383)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2f0f5746a438383)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2f0f5746a438383)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2f0f5746a438383)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2f0f5746a438383)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2f0f5746a438383)]
    fn reference_e2f0f5746a438383(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2f0f5746a438383"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5452754669ad4160(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5452754669AD4160, GROUP_NAME, "count_pcre_d_z_5452754669ad4160")]
    #[bench::empty(args = (0usize), setup = setup_native_5452754669ad4160)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5452754669ad4160)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5452754669ad4160)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5452754669ad4160)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5452754669ad4160)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5452754669ad4160)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5452754669ad4160)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5452754669ad4160)]
    #[bench::space_run(args = (8usize), setup = setup_native_5452754669ad4160)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5452754669ad4160)]
    #[bench::alternating(args = (10usize), setup = setup_native_5452754669ad4160)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5452754669ad4160)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5452754669ad4160)]
    fn native_5452754669ad4160(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5452754669ad4160"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5452754669ad4160(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5452754669AD4160, GROUP_NAME, "count_rust_d_z_5452754669ad4160")]
    #[bench::empty(args = (0usize), setup = setup_rust_5452754669ad4160)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5452754669ad4160)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5452754669ad4160)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5452754669ad4160)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5452754669ad4160)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5452754669ad4160)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5452754669ad4160)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5452754669ad4160)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5452754669ad4160)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5452754669ad4160)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5452754669ad4160)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5452754669ad4160)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5452754669ad4160)]
    fn rust_5452754669ad4160(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5452754669ad4160"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5452754669ad4160(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5452754669AD4160,
        GROUP_NAME,
        "count_rust_d_z_5452754669ad4160"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5452754669ad4160)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5452754669ad4160)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5452754669ad4160)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5452754669ad4160)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5452754669ad4160)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5452754669ad4160)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5452754669ad4160)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5452754669ad4160)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5452754669ad4160)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5452754669ad4160)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5452754669ad4160)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5452754669ad4160)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5452754669ad4160)]
    fn reference_5452754669ad4160(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5452754669ad4160"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb7409a6e3762abc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB7409A6E3762ABC,
        GROUP_NAME,
        "count_pcre_aheight_height_d_3_bb7409a6e3762abc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb7409a6e3762abc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb7409a6e3762abc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb7409a6e3762abc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb7409a6e3762abc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb7409a6e3762abc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb7409a6e3762abc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb7409a6e3762abc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb7409a6e3762abc)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb7409a6e3762abc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb7409a6e3762abc)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb7409a6e3762abc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb7409a6e3762abc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb7409a6e3762abc)]
    fn native_bb7409a6e3762abc(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb7409a6e3762abc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb7409a6e3762abc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB7409A6E3762ABC,
        GROUP_NAME,
        "count_rust_aheight_height_d_3_bb7409a6e3762abc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb7409a6e3762abc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb7409a6e3762abc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb7409a6e3762abc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb7409a6e3762abc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb7409a6e3762abc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb7409a6e3762abc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb7409a6e3762abc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb7409a6e3762abc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb7409a6e3762abc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb7409a6e3762abc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb7409a6e3762abc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb7409a6e3762abc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb7409a6e3762abc)]
    fn rust_bb7409a6e3762abc(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb7409a6e3762abc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb7409a6e3762abc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB7409A6E3762ABC,
        GROUP_NAME,
        "count_rust_aheight_height_d_3_bb7409a6e3762abc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb7409a6e3762abc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb7409a6e3762abc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb7409a6e3762abc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb7409a6e3762abc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb7409a6e3762abc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb7409a6e3762abc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb7409a6e3762abc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb7409a6e3762abc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb7409a6e3762abc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb7409a6e3762abc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb7409a6e3762abc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb7409a6e3762abc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb7409a6e3762abc)]
    fn reference_bb7409a6e3762abc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb7409a6e3762abc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_001d03e2b7c51d83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_001D03E2B7C51D83,
        GROUP_NAME,
        "count_pcre_sqlstate_w_5_001d03e2b7c51d83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_001d03e2b7c51d83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_001d03e2b7c51d83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_001d03e2b7c51d83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_001d03e2b7c51d83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_001d03e2b7c51d83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_001d03e2b7c51d83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_001d03e2b7c51d83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_001d03e2b7c51d83)]
    #[bench::space_run(args = (8usize), setup = setup_native_001d03e2b7c51d83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_001d03e2b7c51d83)]
    #[bench::alternating(args = (10usize), setup = setup_native_001d03e2b7c51d83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_001d03e2b7c51d83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_001d03e2b7c51d83)]
    fn native_001d03e2b7c51d83(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_001d03e2b7c51d83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_001d03e2b7c51d83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_001D03E2B7C51D83,
        GROUP_NAME,
        "count_rust_sqlstate_w_5_001d03e2b7c51d83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_001d03e2b7c51d83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_001d03e2b7c51d83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_001d03e2b7c51d83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_001d03e2b7c51d83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_001d03e2b7c51d83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_001d03e2b7c51d83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_001d03e2b7c51d83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_001d03e2b7c51d83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_001d03e2b7c51d83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_001d03e2b7c51d83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_001d03e2b7c51d83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_001d03e2b7c51d83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_001d03e2b7c51d83)]
    fn rust_001d03e2b7c51d83(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_001d03e2b7c51d83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_001d03e2b7c51d83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_001D03E2B7C51D83,
        GROUP_NAME,
        "count_rust_sqlstate_w_5_001d03e2b7c51d83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_001d03e2b7c51d83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_001d03e2b7c51d83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_001d03e2b7c51d83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_001d03e2b7c51d83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_001d03e2b7c51d83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_001d03e2b7c51d83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_001d03e2b7c51d83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_001d03e2b7c51d83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_001d03e2b7c51d83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_001d03e2b7c51d83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_001d03e2b7c51d83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_001d03e2b7c51d83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_001d03e2b7c51d83)]
    fn reference_001d03e2b7c51d83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_001d03e2b7c51d83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_092f86bcbc46eadd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_092F86BCBC46EADD, GROUP_NAME, "count_rust_16_092f86bcbc46eadd")]
    #[bench::empty(args = (0usize), setup = setup_rust_092f86bcbc46eadd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_092f86bcbc46eadd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_092f86bcbc46eadd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_092f86bcbc46eadd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_092f86bcbc46eadd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_092f86bcbc46eadd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_092f86bcbc46eadd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_092f86bcbc46eadd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_092f86bcbc46eadd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_092f86bcbc46eadd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_092f86bcbc46eadd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_092f86bcbc46eadd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_092f86bcbc46eadd)]
    fn rust_092f86bcbc46eadd(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_092f86bcbc46eadd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_092f86bcbc46eadd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_092F86BCBC46EADD,
        GROUP_NAME,
        "count_rust_16_092f86bcbc46eadd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_092f86bcbc46eadd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_092f86bcbc46eadd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_092f86bcbc46eadd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_092f86bcbc46eadd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_092f86bcbc46eadd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_092f86bcbc46eadd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_092f86bcbc46eadd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_092f86bcbc46eadd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_092f86bcbc46eadd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_092f86bcbc46eadd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_092f86bcbc46eadd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_092f86bcbc46eadd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_092f86bcbc46eadd)]
    fn reference_092f86bcbc46eadd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_092f86bcbc46eadd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd85dcbcfe77ed27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD85DCBCFE77ED27,
        GROUP_NAME,
        "count_pcre_pri_d_1_3_dd85dcbcfe77ed27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd85dcbcfe77ed27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd85dcbcfe77ed27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd85dcbcfe77ed27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd85dcbcfe77ed27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd85dcbcfe77ed27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd85dcbcfe77ed27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd85dcbcfe77ed27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd85dcbcfe77ed27)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd85dcbcfe77ed27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd85dcbcfe77ed27)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd85dcbcfe77ed27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd85dcbcfe77ed27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd85dcbcfe77ed27)]
    fn native_dd85dcbcfe77ed27(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd85dcbcfe77ed27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd85dcbcfe77ed27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD85DCBCFE77ED27,
        GROUP_NAME,
        "count_rust_pri_d_1_3_dd85dcbcfe77ed27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd85dcbcfe77ed27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd85dcbcfe77ed27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd85dcbcfe77ed27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd85dcbcfe77ed27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd85dcbcfe77ed27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd85dcbcfe77ed27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd85dcbcfe77ed27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd85dcbcfe77ed27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd85dcbcfe77ed27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd85dcbcfe77ed27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd85dcbcfe77ed27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd85dcbcfe77ed27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd85dcbcfe77ed27)]
    fn rust_dd85dcbcfe77ed27(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd85dcbcfe77ed27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd85dcbcfe77ed27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD85DCBCFE77ED27,
        GROUP_NAME,
        "count_rust_pri_d_1_3_dd85dcbcfe77ed27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd85dcbcfe77ed27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd85dcbcfe77ed27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd85dcbcfe77ed27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd85dcbcfe77ed27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd85dcbcfe77ed27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd85dcbcfe77ed27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd85dcbcfe77ed27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd85dcbcfe77ed27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd85dcbcfe77ed27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd85dcbcfe77ed27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd85dcbcfe77ed27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd85dcbcfe77ed27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd85dcbcfe77ed27)]
    fn reference_dd85dcbcfe77ed27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd85dcbcfe77ed27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22ca57a52d06cdb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22CA57A52D06CDB7,
        GROUP_NAME,
        "count_pcre_p_segment_p_extra_22ca57a52d06cdb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22ca57a52d06cdb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22ca57a52d06cdb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22ca57a52d06cdb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22ca57a52d06cdb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22ca57a52d06cdb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22ca57a52d06cdb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22ca57a52d06cdb7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22ca57a52d06cdb7)]
    #[bench::space_run(args = (8usize), setup = setup_native_22ca57a52d06cdb7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22ca57a52d06cdb7)]
    #[bench::alternating(args = (10usize), setup = setup_native_22ca57a52d06cdb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22ca57a52d06cdb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22ca57a52d06cdb7)]
    fn native_22ca57a52d06cdb7(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22ca57a52d06cdb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22ca57a52d06cdb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22CA57A52D06CDB7,
        GROUP_NAME,
        "count_rust_p_segment_p_extra_22ca57a52d06cdb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22ca57a52d06cdb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22ca57a52d06cdb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22ca57a52d06cdb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22ca57a52d06cdb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22ca57a52d06cdb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22ca57a52d06cdb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22ca57a52d06cdb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22ca57a52d06cdb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22ca57a52d06cdb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22ca57a52d06cdb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22ca57a52d06cdb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22ca57a52d06cdb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22ca57a52d06cdb7)]
    fn rust_22ca57a52d06cdb7(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22ca57a52d06cdb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22ca57a52d06cdb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22CA57A52D06CDB7,
        GROUP_NAME,
        "count_rust_p_segment_p_extra_22ca57a52d06cdb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22ca57a52d06cdb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22ca57a52d06cdb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22ca57a52d06cdb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22ca57a52d06cdb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22ca57a52d06cdb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22ca57a52d06cdb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22ca57a52d06cdb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22ca57a52d06cdb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22ca57a52d06cdb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22ca57a52d06cdb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22ca57a52d06cdb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22ca57a52d06cdb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22ca57a52d06cdb7)]
    fn reference_22ca57a52d06cdb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22ca57a52d06cdb7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08be70f90c2311b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08BE70F90C2311B5,
        GROUP_NAME,
        "count_pcre_begin_bps_tagged_block_08be70f90c2311b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08be70f90c2311b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08be70f90c2311b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08be70f90c2311b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08be70f90c2311b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08be70f90c2311b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08be70f90c2311b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08be70f90c2311b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08be70f90c2311b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_08be70f90c2311b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08be70f90c2311b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_08be70f90c2311b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08be70f90c2311b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08be70f90c2311b5)]
    fn native_08be70f90c2311b5(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08be70f90c2311b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08be70f90c2311b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08BE70F90C2311B5,
        GROUP_NAME,
        "count_rust_begin_bps_tagged_block_08be70f90c2311b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08be70f90c2311b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08be70f90c2311b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08be70f90c2311b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08be70f90c2311b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08be70f90c2311b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08be70f90c2311b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08be70f90c2311b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08be70f90c2311b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08be70f90c2311b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08be70f90c2311b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08be70f90c2311b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08be70f90c2311b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08be70f90c2311b5)]
    fn rust_08be70f90c2311b5(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08be70f90c2311b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08be70f90c2311b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08BE70F90C2311B5,
        GROUP_NAME,
        "count_rust_begin_bps_tagged_block_08be70f90c2311b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08be70f90c2311b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08be70f90c2311b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08be70f90c2311b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08be70f90c2311b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08be70f90c2311b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08be70f90c2311b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08be70f90c2311b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08be70f90c2311b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08be70f90c2311b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08be70f90c2311b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08be70f90c2311b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08be70f90c2311b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08be70f90c2311b5)]
    fn reference_08be70f90c2311b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08be70f90c2311b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_383ae7de0a80fb01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_383AE7DE0A80FB01,
        GROUP_NAME,
        "count_pcre_begin_bps_tagged_block_383ae7de0a80fb01"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_383ae7de0a80fb01)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_383ae7de0a80fb01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_383ae7de0a80fb01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_383ae7de0a80fb01)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_383ae7de0a80fb01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_383ae7de0a80fb01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_383ae7de0a80fb01)]
    #[bench::zero_run(args = (7usize), setup = setup_native_383ae7de0a80fb01)]
    #[bench::space_run(args = (8usize), setup = setup_native_383ae7de0a80fb01)]
    #[bench::newline_run(args = (9usize), setup = setup_native_383ae7de0a80fb01)]
    #[bench::alternating(args = (10usize), setup = setup_native_383ae7de0a80fb01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_383ae7de0a80fb01)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_383ae7de0a80fb01)]
    fn native_383ae7de0a80fb01(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_383ae7de0a80fb01"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_383ae7de0a80fb01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_383AE7DE0A80FB01,
        GROUP_NAME,
        "count_rust_begin_bps_tagged_block_383ae7de0a80fb01"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_383ae7de0a80fb01)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_383ae7de0a80fb01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_383ae7de0a80fb01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_383ae7de0a80fb01)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_383ae7de0a80fb01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_383ae7de0a80fb01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_383ae7de0a80fb01)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_383ae7de0a80fb01)]
    #[bench::space_run(args = (8usize), setup = setup_rust_383ae7de0a80fb01)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_383ae7de0a80fb01)]
    #[bench::alternating(args = (10usize), setup = setup_rust_383ae7de0a80fb01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_383ae7de0a80fb01)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_383ae7de0a80fb01)]
    fn rust_383ae7de0a80fb01(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_383ae7de0a80fb01"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_383ae7de0a80fb01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_383AE7DE0A80FB01,
        GROUP_NAME,
        "count_rust_begin_bps_tagged_block_383ae7de0a80fb01"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_383ae7de0a80fb01)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_383ae7de0a80fb01)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_383ae7de0a80fb01)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_383ae7de0a80fb01)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_383ae7de0a80fb01)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_383ae7de0a80fb01)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_383ae7de0a80fb01)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_383ae7de0a80fb01)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_383ae7de0a80fb01)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_383ae7de0a80fb01)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_383ae7de0a80fb01)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_383ae7de0a80fb01)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_383ae7de0a80fb01)]
    fn reference_383ae7de0a80fb01(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_383ae7de0a80fb01"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b8f35e24b55ef4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B8F35E24B55EF4E,
        GROUP_NAME,
        "count_pcre_unable_to_create_sub_7b8f35e24b55ef4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b8f35e24b55ef4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b8f35e24b55ef4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b8f35e24b55ef4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b8f35e24b55ef4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b8f35e24b55ef4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b8f35e24b55ef4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b8f35e24b55ef4e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b8f35e24b55ef4e)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b8f35e24b55ef4e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b8f35e24b55ef4e)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b8f35e24b55ef4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b8f35e24b55ef4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b8f35e24b55ef4e)]
    fn native_7b8f35e24b55ef4e(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b8f35e24b55ef4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b8f35e24b55ef4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B8F35E24B55EF4E,
        GROUP_NAME,
        "count_rust_unable_to_create_sub_7b8f35e24b55ef4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b8f35e24b55ef4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b8f35e24b55ef4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b8f35e24b55ef4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b8f35e24b55ef4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b8f35e24b55ef4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b8f35e24b55ef4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b8f35e24b55ef4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b8f35e24b55ef4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b8f35e24b55ef4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b8f35e24b55ef4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b8f35e24b55ef4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b8f35e24b55ef4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b8f35e24b55ef4e)]
    fn rust_7b8f35e24b55ef4e(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b8f35e24b55ef4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b8f35e24b55ef4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B8F35E24B55EF4E,
        GROUP_NAME,
        "count_rust_unable_to_create_sub_7b8f35e24b55ef4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b8f35e24b55ef4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b8f35e24b55ef4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b8f35e24b55ef4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b8f35e24b55ef4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b8f35e24b55ef4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b8f35e24b55ef4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b8f35e24b55ef4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b8f35e24b55ef4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b8f35e24b55ef4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b8f35e24b55ef4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b8f35e24b55ef4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b8f35e24b55ef4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b8f35e24b55ef4e)]
    fn reference_7b8f35e24b55ef4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b8f35e24b55ef4e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ea95bef7ab3be25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7EA95BEF7AB3BE25,
        GROUP_NAME,
        "count_pcre_copyright_and_license_n_7ea95bef7ab3be25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ea95bef7ab3be25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ea95bef7ab3be25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ea95bef7ab3be25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ea95bef7ab3be25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ea95bef7ab3be25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ea95bef7ab3be25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ea95bef7ab3be25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ea95bef7ab3be25)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ea95bef7ab3be25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ea95bef7ab3be25)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ea95bef7ab3be25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ea95bef7ab3be25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ea95bef7ab3be25)]
    fn native_7ea95bef7ab3be25(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ea95bef7ab3be25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ea95bef7ab3be25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EA95BEF7AB3BE25,
        GROUP_NAME,
        "count_rust_copyright_and_license_n_7ea95bef7ab3be25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ea95bef7ab3be25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ea95bef7ab3be25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ea95bef7ab3be25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ea95bef7ab3be25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ea95bef7ab3be25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ea95bef7ab3be25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ea95bef7ab3be25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ea95bef7ab3be25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ea95bef7ab3be25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ea95bef7ab3be25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ea95bef7ab3be25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ea95bef7ab3be25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ea95bef7ab3be25)]
    fn rust_7ea95bef7ab3be25(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ea95bef7ab3be25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ea95bef7ab3be25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EA95BEF7AB3BE25,
        GROUP_NAME,
        "count_rust_copyright_and_license_n_7ea95bef7ab3be25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ea95bef7ab3be25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ea95bef7ab3be25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ea95bef7ab3be25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ea95bef7ab3be25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ea95bef7ab3be25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ea95bef7ab3be25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ea95bef7ab3be25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ea95bef7ab3be25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ea95bef7ab3be25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ea95bef7ab3be25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ea95bef7ab3be25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ea95bef7ab3be25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ea95bef7ab3be25)]
    fn reference_7ea95bef7ab3be25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ea95bef7ab3be25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33a1f4e47be52dd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33A1F4E47BE52DD8,
        GROUP_NAME,
        "count_pcre_head1_33a1f4e47be52dd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33a1f4e47be52dd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33a1f4e47be52dd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33a1f4e47be52dd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33a1f4e47be52dd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33a1f4e47be52dd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33a1f4e47be52dd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33a1f4e47be52dd8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33a1f4e47be52dd8)]
    #[bench::space_run(args = (8usize), setup = setup_native_33a1f4e47be52dd8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33a1f4e47be52dd8)]
    #[bench::alternating(args = (10usize), setup = setup_native_33a1f4e47be52dd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33a1f4e47be52dd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33a1f4e47be52dd8)]
    fn native_33a1f4e47be52dd8(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33a1f4e47be52dd8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33a1f4e47be52dd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_33A1F4E47BE52DD8, GROUP_NAME, "count_rust_head1_33a1f4e47be52dd8")]
    #[bench::empty(args = (0usize), setup = setup_rust_33a1f4e47be52dd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33a1f4e47be52dd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33a1f4e47be52dd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33a1f4e47be52dd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33a1f4e47be52dd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33a1f4e47be52dd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33a1f4e47be52dd8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33a1f4e47be52dd8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33a1f4e47be52dd8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33a1f4e47be52dd8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33a1f4e47be52dd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33a1f4e47be52dd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33a1f4e47be52dd8)]
    fn rust_33a1f4e47be52dd8(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33a1f4e47be52dd8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33a1f4e47be52dd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33A1F4E47BE52DD8,
        GROUP_NAME,
        "count_rust_head1_33a1f4e47be52dd8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33a1f4e47be52dd8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33a1f4e47be52dd8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33a1f4e47be52dd8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33a1f4e47be52dd8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33a1f4e47be52dd8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33a1f4e47be52dd8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33a1f4e47be52dd8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33a1f4e47be52dd8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33a1f4e47be52dd8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33a1f4e47be52dd8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33a1f4e47be52dd8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33a1f4e47be52dd8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33a1f4e47be52dd8)]
    fn reference_33a1f4e47be52dd8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33a1f4e47be52dd8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44666fe2259b0582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44666FE2259B0582,
        GROUP_NAME,
        "count_pcre_https_44666fe2259b0582"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44666fe2259b0582)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44666fe2259b0582)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44666fe2259b0582)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44666fe2259b0582)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44666fe2259b0582)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44666fe2259b0582)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44666fe2259b0582)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44666fe2259b0582)]
    #[bench::space_run(args = (8usize), setup = setup_native_44666fe2259b0582)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44666fe2259b0582)]
    #[bench::alternating(args = (10usize), setup = setup_native_44666fe2259b0582)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44666fe2259b0582)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44666fe2259b0582)]
    fn native_44666fe2259b0582(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44666fe2259b0582"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44666fe2259b0582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_44666FE2259B0582, GROUP_NAME, "count_rust_https_44666fe2259b0582")]
    #[bench::empty(args = (0usize), setup = setup_rust_44666fe2259b0582)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44666fe2259b0582)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44666fe2259b0582)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44666fe2259b0582)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44666fe2259b0582)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44666fe2259b0582)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44666fe2259b0582)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44666fe2259b0582)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44666fe2259b0582)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44666fe2259b0582)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44666fe2259b0582)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44666fe2259b0582)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44666fe2259b0582)]
    fn rust_44666fe2259b0582(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44666fe2259b0582"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44666fe2259b0582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44666FE2259B0582,
        GROUP_NAME,
        "count_rust_https_44666fe2259b0582"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44666fe2259b0582)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44666fe2259b0582)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44666fe2259b0582)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44666fe2259b0582)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44666fe2259b0582)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44666fe2259b0582)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44666fe2259b0582)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44666fe2259b0582)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44666fe2259b0582)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44666fe2259b0582)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44666fe2259b0582)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44666fe2259b0582)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44666fe2259b0582)]
    fn reference_44666fe2259b0582(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44666fe2259b0582"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52b3b9b6ed13e779(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52B3B9B6ED13E779,
        GROUP_NAME,
        "count_pcre_http_search_mcpan_org_52b3b9b6ed13e779"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52b3b9b6ed13e779)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52b3b9b6ed13e779)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52b3b9b6ed13e779)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52b3b9b6ed13e779)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52b3b9b6ed13e779)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52b3b9b6ed13e779)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52b3b9b6ed13e779)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52b3b9b6ed13e779)]
    #[bench::space_run(args = (8usize), setup = setup_native_52b3b9b6ed13e779)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52b3b9b6ed13e779)]
    #[bench::alternating(args = (10usize), setup = setup_native_52b3b9b6ed13e779)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52b3b9b6ed13e779)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52b3b9b6ed13e779)]
    fn native_52b3b9b6ed13e779(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52b3b9b6ed13e779"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52b3b9b6ed13e779(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52B3B9B6ED13E779,
        GROUP_NAME,
        "count_rust_http_search_mcpan_org_52b3b9b6ed13e779"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52b3b9b6ed13e779)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52b3b9b6ed13e779)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52b3b9b6ed13e779)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52b3b9b6ed13e779)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52b3b9b6ed13e779)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52b3b9b6ed13e779)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52b3b9b6ed13e779)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52b3b9b6ed13e779)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52b3b9b6ed13e779)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52b3b9b6ed13e779)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52b3b9b6ed13e779)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52b3b9b6ed13e779)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52b3b9b6ed13e779)]
    fn rust_52b3b9b6ed13e779(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52b3b9b6ed13e779"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52b3b9b6ed13e779(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52B3B9B6ED13E779,
        GROUP_NAME,
        "count_rust_http_search_mcpan_org_52b3b9b6ed13e779"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52b3b9b6ed13e779)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52b3b9b6ed13e779)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52b3b9b6ed13e779)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52b3b9b6ed13e779)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52b3b9b6ed13e779)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52b3b9b6ed13e779)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52b3b9b6ed13e779)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52b3b9b6ed13e779)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52b3b9b6ed13e779)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52b3b9b6ed13e779)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52b3b9b6ed13e779)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52b3b9b6ed13e779)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52b3b9b6ed13e779)]
    fn reference_52b3b9b6ed13e779(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52b3b9b6ed13e779"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9332df85c2d6a2d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9332DF85C2D6A2D7,
        GROUP_NAME,
        "count_pcre_http_http_debian_net_9332df85c2d6a2d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9332df85c2d6a2d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9332df85c2d6a2d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9332df85c2d6a2d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9332df85c2d6a2d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9332df85c2d6a2d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9332df85c2d6a2d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9332df85c2d6a2d7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9332df85c2d6a2d7)]
    #[bench::space_run(args = (8usize), setup = setup_native_9332df85c2d6a2d7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9332df85c2d6a2d7)]
    #[bench::alternating(args = (10usize), setup = setup_native_9332df85c2d6a2d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9332df85c2d6a2d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9332df85c2d6a2d7)]
    fn native_9332df85c2d6a2d7(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9332df85c2d6a2d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9332df85c2d6a2d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9332DF85C2D6A2D7,
        GROUP_NAME,
        "count_rust_http_http_debian_net_9332df85c2d6a2d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9332df85c2d6a2d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9332df85c2d6a2d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9332df85c2d6a2d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9332df85c2d6a2d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9332df85c2d6a2d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9332df85c2d6a2d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9332df85c2d6a2d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9332df85c2d6a2d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9332df85c2d6a2d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9332df85c2d6a2d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9332df85c2d6a2d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9332df85c2d6a2d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9332df85c2d6a2d7)]
    fn rust_9332df85c2d6a2d7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9332df85c2d6a2d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9332df85c2d6a2d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9332DF85C2D6A2D7,
        GROUP_NAME,
        "count_rust_http_http_debian_net_9332df85c2d6a2d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9332df85c2d6a2d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9332df85c2d6a2d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9332df85c2d6a2d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9332df85c2d6a2d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9332df85c2d6a2d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9332df85c2d6a2d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9332df85c2d6a2d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9332df85c2d6a2d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9332df85c2d6a2d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9332df85c2d6a2d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9332df85c2d6a2d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9332df85c2d6a2d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9332df85c2d6a2d7)]
    fn reference_9332df85c2d6a2d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9332df85c2d6a2d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_95be67f90bad32e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_95BE67F90BAD32E9,
        GROUP_NAME,
        "count_pcre_author_95be67f90bad32e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_95be67f90bad32e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_95be67f90bad32e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_95be67f90bad32e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_95be67f90bad32e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_95be67f90bad32e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_95be67f90bad32e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_95be67f90bad32e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_95be67f90bad32e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_95be67f90bad32e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_95be67f90bad32e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_95be67f90bad32e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_95be67f90bad32e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_95be67f90bad32e9)]
    fn native_95be67f90bad32e9(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_95be67f90bad32e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95be67f90bad32e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95BE67F90BAD32E9,
        GROUP_NAME,
        "count_rust_author_95be67f90bad32e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95be67f90bad32e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95be67f90bad32e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95be67f90bad32e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95be67f90bad32e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95be67f90bad32e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95be67f90bad32e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95be67f90bad32e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95be67f90bad32e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95be67f90bad32e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95be67f90bad32e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95be67f90bad32e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95be67f90bad32e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95be67f90bad32e9)]
    fn rust_95be67f90bad32e9(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95be67f90bad32e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95be67f90bad32e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95BE67F90BAD32E9,
        GROUP_NAME,
        "count_rust_author_95be67f90bad32e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95be67f90bad32e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95be67f90bad32e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95be67f90bad32e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95be67f90bad32e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95be67f90bad32e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95be67f90bad32e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95be67f90bad32e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95be67f90bad32e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95be67f90bad32e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95be67f90bad32e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95be67f90bad32e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95be67f90bad32e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95be67f90bad32e9)]
    fn reference_95be67f90bad32e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95be67f90bad32e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98f1eb607a258962(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98F1EB607A258962,
        GROUP_NAME,
        "count_pcre_5_5_5_98f1eb607a258962"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98f1eb607a258962)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98f1eb607a258962)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98f1eb607a258962)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98f1eb607a258962)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98f1eb607a258962)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98f1eb607a258962)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98f1eb607a258962)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98f1eb607a258962)]
    #[bench::space_run(args = (8usize), setup = setup_native_98f1eb607a258962)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98f1eb607a258962)]
    #[bench::alternating(args = (10usize), setup = setup_native_98f1eb607a258962)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98f1eb607a258962)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98f1eb607a258962)]
    fn native_98f1eb607a258962(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98f1eb607a258962"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98f1eb607a258962(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_98F1EB607A258962, GROUP_NAME, "count_rust_5_5_5_98f1eb607a258962")]
    #[bench::empty(args = (0usize), setup = setup_rust_98f1eb607a258962)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98f1eb607a258962)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98f1eb607a258962)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98f1eb607a258962)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98f1eb607a258962)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98f1eb607a258962)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98f1eb607a258962)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98f1eb607a258962)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98f1eb607a258962)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98f1eb607a258962)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98f1eb607a258962)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98f1eb607a258962)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98f1eb607a258962)]
    fn rust_98f1eb607a258962(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98f1eb607a258962"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98f1eb607a258962(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98F1EB607A258962,
        GROUP_NAME,
        "count_rust_5_5_5_98f1eb607a258962"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98f1eb607a258962)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98f1eb607a258962)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98f1eb607a258962)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98f1eb607a258962)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98f1eb607a258962)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98f1eb607a258962)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98f1eb607a258962)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98f1eb607a258962)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98f1eb607a258962)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98f1eb607a258962)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98f1eb607a258962)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98f1eb607a258962)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98f1eb607a258962)]
    fn reference_98f1eb607a258962(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98f1eb607a258962"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a76e4d5f75917103(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A76E4D5F75917103,
        GROUP_NAME,
        "count_pcre_ftp_ftp_cpan_org_a76e4d5f75917103"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a76e4d5f75917103)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a76e4d5f75917103)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a76e4d5f75917103)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a76e4d5f75917103)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a76e4d5f75917103)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a76e4d5f75917103)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a76e4d5f75917103)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a76e4d5f75917103)]
    #[bench::space_run(args = (8usize), setup = setup_native_a76e4d5f75917103)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a76e4d5f75917103)]
    #[bench::alternating(args = (10usize), setup = setup_native_a76e4d5f75917103)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a76e4d5f75917103)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a76e4d5f75917103)]
    fn native_a76e4d5f75917103(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a76e4d5f75917103"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a76e4d5f75917103(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A76E4D5F75917103,
        GROUP_NAME,
        "count_rust_ftp_ftp_cpan_org_a76e4d5f75917103"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a76e4d5f75917103)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a76e4d5f75917103)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a76e4d5f75917103)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a76e4d5f75917103)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a76e4d5f75917103)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a76e4d5f75917103)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a76e4d5f75917103)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a76e4d5f75917103)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a76e4d5f75917103)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a76e4d5f75917103)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a76e4d5f75917103)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a76e4d5f75917103)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a76e4d5f75917103)]
    fn rust_a76e4d5f75917103(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a76e4d5f75917103"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a76e4d5f75917103(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A76E4D5F75917103,
        GROUP_NAME,
        "count_rust_ftp_ftp_cpan_org_a76e4d5f75917103"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a76e4d5f75917103)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a76e4d5f75917103)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a76e4d5f75917103)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a76e4d5f75917103)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a76e4d5f75917103)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a76e4d5f75917103)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a76e4d5f75917103)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a76e4d5f75917103)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a76e4d5f75917103)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a76e4d5f75917103)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a76e4d5f75917103)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a76e4d5f75917103)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a76e4d5f75917103)]
    fn reference_a76e4d5f75917103(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a76e4d5f75917103"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b04ad8dc36ed511f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B04AD8DC36ED511F,
        GROUP_NAME,
        "count_pcre_protocols_b04ad8dc36ed511f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b04ad8dc36ed511f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b04ad8dc36ed511f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b04ad8dc36ed511f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b04ad8dc36ed511f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b04ad8dc36ed511f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b04ad8dc36ed511f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b04ad8dc36ed511f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b04ad8dc36ed511f)]
    #[bench::space_run(args = (8usize), setup = setup_native_b04ad8dc36ed511f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b04ad8dc36ed511f)]
    #[bench::alternating(args = (10usize), setup = setup_native_b04ad8dc36ed511f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b04ad8dc36ed511f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b04ad8dc36ed511f)]
    fn native_b04ad8dc36ed511f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b04ad8dc36ed511f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b04ad8dc36ed511f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B04AD8DC36ED511F,
        GROUP_NAME,
        "count_rust_protocols_b04ad8dc36ed511f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b04ad8dc36ed511f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b04ad8dc36ed511f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b04ad8dc36ed511f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b04ad8dc36ed511f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b04ad8dc36ed511f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b04ad8dc36ed511f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b04ad8dc36ed511f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b04ad8dc36ed511f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b04ad8dc36ed511f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b04ad8dc36ed511f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b04ad8dc36ed511f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b04ad8dc36ed511f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b04ad8dc36ed511f)]
    fn rust_b04ad8dc36ed511f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b04ad8dc36ed511f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b04ad8dc36ed511f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B04AD8DC36ED511F,
        GROUP_NAME,
        "count_rust_protocols_b04ad8dc36ed511f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b04ad8dc36ed511f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b04ad8dc36ed511f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b04ad8dc36ed511f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b04ad8dc36ed511f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b04ad8dc36ed511f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b04ad8dc36ed511f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b04ad8dc36ed511f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b04ad8dc36ed511f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b04ad8dc36ed511f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b04ad8dc36ed511f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b04ad8dc36ed511f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b04ad8dc36ed511f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b04ad8dc36ed511f)]
    fn reference_b04ad8dc36ed511f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b04ad8dc36ed511f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0cbb8f33da33e2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0CBB8F33DA33E2D,
        GROUP_NAME,
        "count_pcre_libpath_e0cbb8f33da33e2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0cbb8f33da33e2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0cbb8f33da33e2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0cbb8f33da33e2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0cbb8f33da33e2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0cbb8f33da33e2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0cbb8f33da33e2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0cbb8f33da33e2d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0cbb8f33da33e2d)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0cbb8f33da33e2d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0cbb8f33da33e2d)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0cbb8f33da33e2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0cbb8f33da33e2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0cbb8f33da33e2d)]
    fn native_e0cbb8f33da33e2d(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0cbb8f33da33e2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0cbb8f33da33e2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0CBB8F33DA33E2D,
        GROUP_NAME,
        "count_rust_libpath_e0cbb8f33da33e2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0cbb8f33da33e2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0cbb8f33da33e2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0cbb8f33da33e2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0cbb8f33da33e2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0cbb8f33da33e2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0cbb8f33da33e2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0cbb8f33da33e2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0cbb8f33da33e2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0cbb8f33da33e2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0cbb8f33da33e2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0cbb8f33da33e2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0cbb8f33da33e2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0cbb8f33da33e2d)]
    fn rust_e0cbb8f33da33e2d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0cbb8f33da33e2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0cbb8f33da33e2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0CBB8F33DA33E2D,
        GROUP_NAME,
        "count_rust_libpath_e0cbb8f33da33e2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0cbb8f33da33e2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0cbb8f33da33e2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0cbb8f33da33e2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0cbb8f33da33e2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0cbb8f33da33e2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0cbb8f33da33e2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0cbb8f33da33e2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0cbb8f33da33e2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0cbb8f33da33e2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0cbb8f33da33e2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0cbb8f33da33e2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0cbb8f33da33e2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0cbb8f33da33e2d)]
    fn reference_e0cbb8f33da33e2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0cbb8f33da33e2d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4368d71a3c4daff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4368D71A3C4DAFF,
        GROUP_NAME,
        "count_pcre_head2_f4368d71a3c4daff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4368d71a3c4daff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4368d71a3c4daff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4368d71a3c4daff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4368d71a3c4daff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4368d71a3c4daff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4368d71a3c4daff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4368d71a3c4daff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4368d71a3c4daff)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4368d71a3c4daff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4368d71a3c4daff)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4368d71a3c4daff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4368d71a3c4daff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4368d71a3c4daff)]
    fn native_f4368d71a3c4daff(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4368d71a3c4daff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4368d71a3c4daff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F4368D71A3C4DAFF, GROUP_NAME, "count_rust_head2_f4368d71a3c4daff")]
    #[bench::empty(args = (0usize), setup = setup_rust_f4368d71a3c4daff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4368d71a3c4daff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4368d71a3c4daff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4368d71a3c4daff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4368d71a3c4daff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4368d71a3c4daff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4368d71a3c4daff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4368d71a3c4daff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4368d71a3c4daff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4368d71a3c4daff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4368d71a3c4daff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4368d71a3c4daff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4368d71a3c4daff)]
    fn rust_f4368d71a3c4daff(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4368d71a3c4daff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4368d71a3c4daff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4368D71A3C4DAFF,
        GROUP_NAME,
        "count_rust_head2_f4368d71a3c4daff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4368d71a3c4daff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4368d71a3c4daff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4368d71a3c4daff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4368d71a3c4daff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4368d71a3c4daff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4368d71a3c4daff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4368d71a3c4daff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4368d71a3c4daff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4368d71a3c4daff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4368d71a3c4daff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4368d71a3c4daff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4368d71a3c4daff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4368d71a3c4daff)]
    fn reference_f4368d71a3c4daff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4368d71a3c4daff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4f8d5be28c9d678(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4F8D5BE28C9D678,
        GROUP_NAME,
        "count_pcre_git_anonscm_debian_org_f4f8d5be28c9d678"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4f8d5be28c9d678)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4f8d5be28c9d678)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4f8d5be28c9d678)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4f8d5be28c9d678)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4f8d5be28c9d678)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4f8d5be28c9d678)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4f8d5be28c9d678)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4f8d5be28c9d678)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4f8d5be28c9d678)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4f8d5be28c9d678)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4f8d5be28c9d678)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4f8d5be28c9d678)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4f8d5be28c9d678)]
    fn native_f4f8d5be28c9d678(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4f8d5be28c9d678"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4f8d5be28c9d678(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4F8D5BE28C9D678,
        GROUP_NAME,
        "count_rust_git_anonscm_debian_org_f4f8d5be28c9d678"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4f8d5be28c9d678)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4f8d5be28c9d678)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4f8d5be28c9d678)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4f8d5be28c9d678)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4f8d5be28c9d678)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4f8d5be28c9d678)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4f8d5be28c9d678)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4f8d5be28c9d678)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4f8d5be28c9d678)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4f8d5be28c9d678)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4f8d5be28c9d678)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4f8d5be28c9d678)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4f8d5be28c9d678)]
    fn rust_f4f8d5be28c9d678(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4f8d5be28c9d678"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4f8d5be28c9d678(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4F8D5BE28C9D678,
        GROUP_NAME,
        "count_rust_git_anonscm_debian_org_f4f8d5be28c9d678"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4f8d5be28c9d678)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4f8d5be28c9d678)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4f8d5be28c9d678)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4f8d5be28c9d678)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4f8d5be28c9d678)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4f8d5be28c9d678)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4f8d5be28c9d678)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4f8d5be28c9d678)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4f8d5be28c9d678)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4f8d5be28c9d678)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4f8d5be28c9d678)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4f8d5be28c9d678)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4f8d5be28c9d678)]
    fn reference_f4f8d5be28c9d678(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4f8d5be28c9d678"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11cb2161f0fe186c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11CB2161F0FE186C,
        GROUP_NAME,
        "count_rust_abadge_z_11cb2161f0fe186c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11cb2161f0fe186c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11cb2161f0fe186c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11cb2161f0fe186c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11cb2161f0fe186c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11cb2161f0fe186c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11cb2161f0fe186c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11cb2161f0fe186c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11cb2161f0fe186c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11cb2161f0fe186c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11cb2161f0fe186c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11cb2161f0fe186c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11cb2161f0fe186c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11cb2161f0fe186c)]
    fn rust_11cb2161f0fe186c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11cb2161f0fe186c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11cb2161f0fe186c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11CB2161F0FE186C,
        GROUP_NAME,
        "count_rust_abadge_z_11cb2161f0fe186c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11cb2161f0fe186c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11cb2161f0fe186c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11cb2161f0fe186c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11cb2161f0fe186c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11cb2161f0fe186c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11cb2161f0fe186c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11cb2161f0fe186c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11cb2161f0fe186c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11cb2161f0fe186c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11cb2161f0fe186c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11cb2161f0fe186c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11cb2161f0fe186c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11cb2161f0fe186c)]
    fn reference_11cb2161f0fe186c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11cb2161f0fe186c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_183b11a521c17d54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_183B11A521C17D54,
        GROUP_NAME,
        "count_pcre_i_run_bundle_183b11a521c17d54"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_183b11a521c17d54)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_183b11a521c17d54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_183b11a521c17d54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_183b11a521c17d54)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_183b11a521c17d54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_183b11a521c17d54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_183b11a521c17d54)]
    #[bench::zero_run(args = (7usize), setup = setup_native_183b11a521c17d54)]
    #[bench::space_run(args = (8usize), setup = setup_native_183b11a521c17d54)]
    #[bench::newline_run(args = (9usize), setup = setup_native_183b11a521c17d54)]
    #[bench::alternating(args = (10usize), setup = setup_native_183b11a521c17d54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_183b11a521c17d54)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_183b11a521c17d54)]
    fn native_183b11a521c17d54(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_183b11a521c17d54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_183b11a521c17d54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_183B11A521C17D54,
        GROUP_NAME,
        "count_rust_i_run_bundle_183b11a521c17d54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_183b11a521c17d54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_183b11a521c17d54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_183b11a521c17d54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_183b11a521c17d54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_183b11a521c17d54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_183b11a521c17d54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_183b11a521c17d54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_183b11a521c17d54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_183b11a521c17d54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_183b11a521c17d54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_183b11a521c17d54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_183b11a521c17d54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_183b11a521c17d54)]
    fn rust_183b11a521c17d54(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_183b11a521c17d54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_183b11a521c17d54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_183B11A521C17D54,
        GROUP_NAME,
        "count_rust_i_run_bundle_183b11a521c17d54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_183b11a521c17d54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_183b11a521c17d54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_183b11a521c17d54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_183b11a521c17d54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_183b11a521c17d54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_183b11a521c17d54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_183b11a521c17d54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_183b11a521c17d54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_183b11a521c17d54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_183b11a521c17d54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_183b11a521c17d54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_183b11a521c17d54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_183b11a521c17d54)]
    fn reference_183b11a521c17d54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_183b11a521c17d54"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20b99af464e0bd4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20B99AF464E0BD4F,
        GROUP_NAME,
        "count_pcre_i_run_gem_20b99af464e0bd4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20b99af464e0bd4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20b99af464e0bd4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20b99af464e0bd4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20b99af464e0bd4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20b99af464e0bd4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20b99af464e0bd4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20b99af464e0bd4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20b99af464e0bd4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_20b99af464e0bd4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20b99af464e0bd4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_20b99af464e0bd4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20b99af464e0bd4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20b99af464e0bd4f)]
    fn native_20b99af464e0bd4f(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20b99af464e0bd4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20b99af464e0bd4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20B99AF464E0BD4F,
        GROUP_NAME,
        "count_rust_i_run_gem_20b99af464e0bd4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20b99af464e0bd4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20b99af464e0bd4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20b99af464e0bd4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20b99af464e0bd4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20b99af464e0bd4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20b99af464e0bd4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20b99af464e0bd4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20b99af464e0bd4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20b99af464e0bd4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20b99af464e0bd4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20b99af464e0bd4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20b99af464e0bd4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20b99af464e0bd4f)]
    fn rust_20b99af464e0bd4f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20b99af464e0bd4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20b99af464e0bd4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20B99AF464E0BD4F,
        GROUP_NAME,
        "count_rust_i_run_gem_20b99af464e0bd4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20b99af464e0bd4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20b99af464e0bd4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20b99af464e0bd4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20b99af464e0bd4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20b99af464e0bd4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20b99af464e0bd4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20b99af464e0bd4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20b99af464e0bd4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20b99af464e0bd4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20b99af464e0bd4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20b99af464e0bd4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20b99af464e0bd4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20b99af464e0bd4f)]
    fn reference_20b99af464e0bd4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20b99af464e0bd4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5caa9a7d0cf3bcb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CAA9A7D0CF3BCB8,
        GROUP_NAME,
        "count_rust_abefore_z_5caa9a7d0cf3bcb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5caa9a7d0cf3bcb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5caa9a7d0cf3bcb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5caa9a7d0cf3bcb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5caa9a7d0cf3bcb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5caa9a7d0cf3bcb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5caa9a7d0cf3bcb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5caa9a7d0cf3bcb8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5caa9a7d0cf3bcb8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5caa9a7d0cf3bcb8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5caa9a7d0cf3bcb8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5caa9a7d0cf3bcb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5caa9a7d0cf3bcb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5caa9a7d0cf3bcb8)]
    fn rust_5caa9a7d0cf3bcb8(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5caa9a7d0cf3bcb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5caa9a7d0cf3bcb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CAA9A7D0CF3BCB8,
        GROUP_NAME,
        "count_rust_abefore_z_5caa9a7d0cf3bcb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5caa9a7d0cf3bcb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5caa9a7d0cf3bcb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5caa9a7d0cf3bcb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5caa9a7d0cf3bcb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5caa9a7d0cf3bcb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5caa9a7d0cf3bcb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5caa9a7d0cf3bcb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5caa9a7d0cf3bcb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5caa9a7d0cf3bcb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5caa9a7d0cf3bcb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5caa9a7d0cf3bcb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5caa9a7d0cf3bcb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5caa9a7d0cf3bcb8)]
    fn reference_5caa9a7d0cf3bcb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5caa9a7d0cf3bcb8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1d48fe04f27c3c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1D48FE04F27C3C6,
        GROUP_NAME,
        "count_pcre_language_a1d48fe04f27c3c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1d48fe04f27c3c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1d48fe04f27c3c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1d48fe04f27c3c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1d48fe04f27c3c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1d48fe04f27c3c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1d48fe04f27c3c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1d48fe04f27c3c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1d48fe04f27c3c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1d48fe04f27c3c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1d48fe04f27c3c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1d48fe04f27c3c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1d48fe04f27c3c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1d48fe04f27c3c6)]
    fn native_a1d48fe04f27c3c6(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1d48fe04f27c3c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1d48fe04f27c3c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1D48FE04F27C3C6,
        GROUP_NAME,
        "count_rust_language_a1d48fe04f27c3c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1d48fe04f27c3c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1d48fe04f27c3c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1d48fe04f27c3c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1d48fe04f27c3c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1d48fe04f27c3c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1d48fe04f27c3c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1d48fe04f27c3c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1d48fe04f27c3c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1d48fe04f27c3c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1d48fe04f27c3c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1d48fe04f27c3c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1d48fe04f27c3c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1d48fe04f27c3c6)]
    fn rust_a1d48fe04f27c3c6(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1d48fe04f27c3c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1d48fe04f27c3c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1D48FE04F27C3C6,
        GROUP_NAME,
        "count_rust_language_a1d48fe04f27c3c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1d48fe04f27c3c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1d48fe04f27c3c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1d48fe04f27c3c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1d48fe04f27c3c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1d48fe04f27c3c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1d48fe04f27c3c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1d48fe04f27c3c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1d48fe04f27c3c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1d48fe04f27c3c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1d48fe04f27c3c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1d48fe04f27c3c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1d48fe04f27c3c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1d48fe04f27c3c6)]
    fn reference_a1d48fe04f27c3c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1d48fe04f27c3c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a24fb89e4b1c7365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A24FB89E4B1C7365,
        GROUP_NAME,
        "count_rust_acreated_z_a24fb89e4b1c7365"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a24fb89e4b1c7365)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a24fb89e4b1c7365)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a24fb89e4b1c7365)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a24fb89e4b1c7365)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a24fb89e4b1c7365)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a24fb89e4b1c7365)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a24fb89e4b1c7365)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a24fb89e4b1c7365)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a24fb89e4b1c7365)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a24fb89e4b1c7365)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a24fb89e4b1c7365)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a24fb89e4b1c7365)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a24fb89e4b1c7365)]
    fn rust_a24fb89e4b1c7365(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a24fb89e4b1c7365"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a24fb89e4b1c7365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A24FB89E4B1C7365,
        GROUP_NAME,
        "count_rust_acreated_z_a24fb89e4b1c7365"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a24fb89e4b1c7365)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a24fb89e4b1c7365)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a24fb89e4b1c7365)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a24fb89e4b1c7365)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a24fb89e4b1c7365)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a24fb89e4b1c7365)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a24fb89e4b1c7365)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a24fb89e4b1c7365)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a24fb89e4b1c7365)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a24fb89e4b1c7365)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a24fb89e4b1c7365)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a24fb89e4b1c7365)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a24fb89e4b1c7365)]
    fn reference_a24fb89e4b1c7365(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a24fb89e4b1c7365"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6dbe833fa242e6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6DBE833FA242E6B,
        GROUP_NAME,
        "count_pcre_i_run_jekyll_b6dbe833fa242e6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6dbe833fa242e6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6dbe833fa242e6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6dbe833fa242e6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6dbe833fa242e6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6dbe833fa242e6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6dbe833fa242e6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6dbe833fa242e6b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6dbe833fa242e6b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6dbe833fa242e6b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6dbe833fa242e6b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6dbe833fa242e6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6dbe833fa242e6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6dbe833fa242e6b)]
    fn native_b6dbe833fa242e6b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6dbe833fa242e6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6dbe833fa242e6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6DBE833FA242E6B,
        GROUP_NAME,
        "count_rust_i_run_jekyll_b6dbe833fa242e6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6dbe833fa242e6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6dbe833fa242e6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6dbe833fa242e6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6dbe833fa242e6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6dbe833fa242e6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6dbe833fa242e6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6dbe833fa242e6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6dbe833fa242e6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6dbe833fa242e6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6dbe833fa242e6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6dbe833fa242e6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6dbe833fa242e6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6dbe833fa242e6b)]
    fn rust_b6dbe833fa242e6b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6dbe833fa242e6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6dbe833fa242e6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6DBE833FA242E6B,
        GROUP_NAME,
        "count_rust_i_run_jekyll_b6dbe833fa242e6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6dbe833fa242e6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6dbe833fa242e6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6dbe833fa242e6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6dbe833fa242e6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6dbe833fa242e6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6dbe833fa242e6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6dbe833fa242e6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6dbe833fa242e6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6dbe833fa242e6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6dbe833fa242e6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6dbe833fa242e6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6dbe833fa242e6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6dbe833fa242e6b)]
    fn reference_b6dbe833fa242e6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6dbe833fa242e6b"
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
                criterion::BenchmarkId::new(RUST_9C20E4A7473DA7D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c20e4a7473da7d8(regime);
                    bencher.iter(|| rust_9c20e4a7473da7d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C20E4A7473DA7D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c20e4a7473da7d8(regime);
                    bencher.iter(|| reference_9c20e4a7473da7d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1C43AC5B7725150.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1c43ac5b7725150(regime);
                    bencher.iter(|| native_a1c43ac5b7725150(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1C43AC5B7725150.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1c43ac5b7725150(regime);
                    bencher.iter(|| rust_a1c43ac5b7725150(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1C43AC5B7725150.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1c43ac5b7725150(regime);
                    bencher.iter(|| reference_a1c43ac5b7725150(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1DAFE96FDDE351DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1dafe96fdde351de(regime);
                    bencher.iter(|| native_1dafe96fdde351de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DAFE96FDDE351DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1dafe96fdde351de(regime);
                    bencher.iter(|| rust_1dafe96fdde351de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DAFE96FDDE351DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1dafe96fdde351de(regime);
                    bencher.iter(|| reference_1dafe96fdde351de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2F0F5746A438383.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2f0f5746a438383(regime);
                    bencher.iter(|| native_e2f0f5746a438383(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2F0F5746A438383.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2f0f5746a438383(regime);
                    bencher.iter(|| rust_e2f0f5746a438383(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2F0F5746A438383.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2f0f5746a438383(regime);
                    bencher.iter(|| reference_e2f0f5746a438383(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5452754669AD4160.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5452754669ad4160(regime);
                    bencher.iter(|| native_5452754669ad4160(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5452754669AD4160.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5452754669ad4160(regime);
                    bencher.iter(|| rust_5452754669ad4160(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5452754669AD4160.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5452754669ad4160(regime);
                    bencher.iter(|| reference_5452754669ad4160(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB7409A6E3762ABC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb7409a6e3762abc(regime);
                    bencher.iter(|| native_bb7409a6e3762abc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB7409A6E3762ABC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb7409a6e3762abc(regime);
                    bencher.iter(|| rust_bb7409a6e3762abc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB7409A6E3762ABC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb7409a6e3762abc(regime);
                    bencher.iter(|| reference_bb7409a6e3762abc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_001D03E2B7C51D83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_001d03e2b7c51d83(regime);
                    bencher.iter(|| native_001d03e2b7c51d83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_001D03E2B7C51D83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_001d03e2b7c51d83(regime);
                    bencher.iter(|| rust_001d03e2b7c51d83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_001D03E2B7C51D83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_001d03e2b7c51d83(regime);
                    bencher.iter(|| reference_001d03e2b7c51d83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_092F86BCBC46EADD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_092f86bcbc46eadd(regime);
                    bencher.iter(|| rust_092f86bcbc46eadd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_092F86BCBC46EADD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_092f86bcbc46eadd(regime);
                    bencher.iter(|| reference_092f86bcbc46eadd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD85DCBCFE77ED27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd85dcbcfe77ed27(regime);
                    bencher.iter(|| native_dd85dcbcfe77ed27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD85DCBCFE77ED27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd85dcbcfe77ed27(regime);
                    bencher.iter(|| rust_dd85dcbcfe77ed27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD85DCBCFE77ED27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd85dcbcfe77ed27(regime);
                    bencher.iter(|| reference_dd85dcbcfe77ed27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22CA57A52D06CDB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22ca57a52d06cdb7(regime);
                    bencher.iter(|| native_22ca57a52d06cdb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22CA57A52D06CDB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22ca57a52d06cdb7(regime);
                    bencher.iter(|| rust_22ca57a52d06cdb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22CA57A52D06CDB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22ca57a52d06cdb7(regime);
                    bencher.iter(|| reference_22ca57a52d06cdb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08BE70F90C2311B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08be70f90c2311b5(regime);
                    bencher.iter(|| native_08be70f90c2311b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08BE70F90C2311B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08be70f90c2311b5(regime);
                    bencher.iter(|| rust_08be70f90c2311b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08BE70F90C2311B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08be70f90c2311b5(regime);
                    bencher.iter(|| reference_08be70f90c2311b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_383AE7DE0A80FB01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_383ae7de0a80fb01(regime);
                    bencher.iter(|| native_383ae7de0a80fb01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_383AE7DE0A80FB01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_383ae7de0a80fb01(regime);
                    bencher.iter(|| rust_383ae7de0a80fb01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_383AE7DE0A80FB01.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_383ae7de0a80fb01(regime);
                    bencher.iter(|| reference_383ae7de0a80fb01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B8F35E24B55EF4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b8f35e24b55ef4e(regime);
                    bencher.iter(|| native_7b8f35e24b55ef4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B8F35E24B55EF4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b8f35e24b55ef4e(regime);
                    bencher.iter(|| rust_7b8f35e24b55ef4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B8F35E24B55EF4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b8f35e24b55ef4e(regime);
                    bencher.iter(|| reference_7b8f35e24b55ef4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7EA95BEF7AB3BE25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ea95bef7ab3be25(regime);
                    bencher.iter(|| native_7ea95bef7ab3be25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EA95BEF7AB3BE25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ea95bef7ab3be25(regime);
                    bencher.iter(|| rust_7ea95bef7ab3be25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EA95BEF7AB3BE25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ea95bef7ab3be25(regime);
                    bencher.iter(|| reference_7ea95bef7ab3be25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33A1F4E47BE52DD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33a1f4e47be52dd8(regime);
                    bencher.iter(|| native_33a1f4e47be52dd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33A1F4E47BE52DD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33a1f4e47be52dd8(regime);
                    bencher.iter(|| rust_33a1f4e47be52dd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33A1F4E47BE52DD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33a1f4e47be52dd8(regime);
                    bencher.iter(|| reference_33a1f4e47be52dd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44666FE2259B0582.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44666fe2259b0582(regime);
                    bencher.iter(|| native_44666fe2259b0582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44666FE2259B0582.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44666fe2259b0582(regime);
                    bencher.iter(|| rust_44666fe2259b0582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44666FE2259B0582.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44666fe2259b0582(regime);
                    bencher.iter(|| reference_44666fe2259b0582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52B3B9B6ED13E779.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52b3b9b6ed13e779(regime);
                    bencher.iter(|| native_52b3b9b6ed13e779(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52B3B9B6ED13E779.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52b3b9b6ed13e779(regime);
                    bencher.iter(|| rust_52b3b9b6ed13e779(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52B3B9B6ED13E779.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52b3b9b6ed13e779(regime);
                    bencher.iter(|| reference_52b3b9b6ed13e779(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9332DF85C2D6A2D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9332df85c2d6a2d7(regime);
                    bencher.iter(|| native_9332df85c2d6a2d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9332DF85C2D6A2D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9332df85c2d6a2d7(regime);
                    bencher.iter(|| rust_9332df85c2d6a2d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9332DF85C2D6A2D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9332df85c2d6a2d7(regime);
                    bencher.iter(|| reference_9332df85c2d6a2d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_95BE67F90BAD32E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_95be67f90bad32e9(regime);
                    bencher.iter(|| native_95be67f90bad32e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95BE67F90BAD32E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95be67f90bad32e9(regime);
                    bencher.iter(|| rust_95be67f90bad32e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95BE67F90BAD32E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95be67f90bad32e9(regime);
                    bencher.iter(|| reference_95be67f90bad32e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98F1EB607A258962.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98f1eb607a258962(regime);
                    bencher.iter(|| native_98f1eb607a258962(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98F1EB607A258962.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98f1eb607a258962(regime);
                    bencher.iter(|| rust_98f1eb607a258962(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98F1EB607A258962.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98f1eb607a258962(regime);
                    bencher.iter(|| reference_98f1eb607a258962(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A76E4D5F75917103.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a76e4d5f75917103(regime);
                    bencher.iter(|| native_a76e4d5f75917103(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A76E4D5F75917103.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a76e4d5f75917103(regime);
                    bencher.iter(|| rust_a76e4d5f75917103(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A76E4D5F75917103.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a76e4d5f75917103(regime);
                    bencher.iter(|| reference_a76e4d5f75917103(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B04AD8DC36ED511F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b04ad8dc36ed511f(regime);
                    bencher.iter(|| native_b04ad8dc36ed511f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B04AD8DC36ED511F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b04ad8dc36ed511f(regime);
                    bencher.iter(|| rust_b04ad8dc36ed511f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B04AD8DC36ED511F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b04ad8dc36ed511f(regime);
                    bencher.iter(|| reference_b04ad8dc36ed511f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0CBB8F33DA33E2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0cbb8f33da33e2d(regime);
                    bencher.iter(|| native_e0cbb8f33da33e2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0CBB8F33DA33E2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0cbb8f33da33e2d(regime);
                    bencher.iter(|| rust_e0cbb8f33da33e2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0CBB8F33DA33E2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0cbb8f33da33e2d(regime);
                    bencher.iter(|| reference_e0cbb8f33da33e2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4368D71A3C4DAFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4368d71a3c4daff(regime);
                    bencher.iter(|| native_f4368d71a3c4daff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4368D71A3C4DAFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4368d71a3c4daff(regime);
                    bencher.iter(|| rust_f4368d71a3c4daff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4368D71A3C4DAFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4368d71a3c4daff(regime);
                    bencher.iter(|| reference_f4368d71a3c4daff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4F8D5BE28C9D678.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4f8d5be28c9d678(regime);
                    bencher.iter(|| native_f4f8d5be28c9d678(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4F8D5BE28C9D678.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4f8d5be28c9d678(regime);
                    bencher.iter(|| rust_f4f8d5be28c9d678(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4F8D5BE28C9D678.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4f8d5be28c9d678(regime);
                    bencher.iter(|| reference_f4f8d5be28c9d678(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11CB2161F0FE186C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11cb2161f0fe186c(regime);
                    bencher.iter(|| rust_11cb2161f0fe186c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11CB2161F0FE186C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11cb2161f0fe186c(regime);
                    bencher.iter(|| reference_11cb2161f0fe186c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_183B11A521C17D54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_183b11a521c17d54(regime);
                    bencher.iter(|| native_183b11a521c17d54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_183B11A521C17D54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_183b11a521c17d54(regime);
                    bencher.iter(|| rust_183b11a521c17d54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_183B11A521C17D54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_183b11a521c17d54(regime);
                    bencher.iter(|| reference_183b11a521c17d54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20B99AF464E0BD4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20b99af464e0bd4f(regime);
                    bencher.iter(|| native_20b99af464e0bd4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20B99AF464E0BD4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20b99af464e0bd4f(regime);
                    bencher.iter(|| rust_20b99af464e0bd4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20B99AF464E0BD4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20b99af464e0bd4f(regime);
                    bencher.iter(|| reference_20b99af464e0bd4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CAA9A7D0CF3BCB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5caa9a7d0cf3bcb8(regime);
                    bencher.iter(|| rust_5caa9a7d0cf3bcb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CAA9A7D0CF3BCB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5caa9a7d0cf3bcb8(regime);
                    bencher.iter(|| reference_5caa9a7d0cf3bcb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1D48FE04F27C3C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1d48fe04f27c3c6(regime);
                    bencher.iter(|| native_a1d48fe04f27c3c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1D48FE04F27C3C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1d48fe04f27c3c6(regime);
                    bencher.iter(|| rust_a1d48fe04f27c3c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1D48FE04F27C3C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1d48fe04f27c3c6(regime);
                    bencher.iter(|| reference_a1d48fe04f27c3c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A24FB89E4B1C7365.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a24fb89e4b1c7365(regime);
                    bencher.iter(|| rust_a24fb89e4b1c7365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A24FB89E4B1C7365.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a24fb89e4b1c7365(regime);
                    bencher.iter(|| reference_a24fb89e4b1c7365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6DBE833FA242E6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6dbe833fa242e6b(regime);
                    bencher.iter(|| native_b6dbe833fa242e6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6DBE833FA242E6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6dbe833fa242e6b(regime);
                    bencher.iter(|| rust_b6dbe833fa242e6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6DBE833FA242E6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6dbe833fa242e6b(regime);
                    bencher.iter(|| reference_b6dbe833fa242e6b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_9C20E4A7473DA7D8 , REFERENCE_9C20E4A7473DA7D8 , NATIVE_A1C43AC5B7725150 , RUST_A1C43AC5B7725150 , REFERENCE_A1C43AC5B7725150 , NATIVE_1DAFE96FDDE351DE , RUST_1DAFE96FDDE351DE , REFERENCE_1DAFE96FDDE351DE , NATIVE_E2F0F5746A438383 , RUST_E2F0F5746A438383 , REFERENCE_E2F0F5746A438383 , NATIVE_5452754669AD4160 , RUST_5452754669AD4160 , REFERENCE_5452754669AD4160 , NATIVE_BB7409A6E3762ABC , RUST_BB7409A6E3762ABC , REFERENCE_BB7409A6E3762ABC , NATIVE_001D03E2B7C51D83 , RUST_001D03E2B7C51D83 , REFERENCE_001D03E2B7C51D83 , RUST_092F86BCBC46EADD , REFERENCE_092F86BCBC46EADD , NATIVE_DD85DCBCFE77ED27 , RUST_DD85DCBCFE77ED27 , REFERENCE_DD85DCBCFE77ED27 , NATIVE_22CA57A52D06CDB7 , RUST_22CA57A52D06CDB7 , REFERENCE_22CA57A52D06CDB7 , NATIVE_08BE70F90C2311B5 , RUST_08BE70F90C2311B5 , REFERENCE_08BE70F90C2311B5 , NATIVE_383AE7DE0A80FB01 , RUST_383AE7DE0A80FB01 , REFERENCE_383AE7DE0A80FB01 , NATIVE_7B8F35E24B55EF4E , RUST_7B8F35E24B55EF4E , REFERENCE_7B8F35E24B55EF4E , NATIVE_7EA95BEF7AB3BE25 , RUST_7EA95BEF7AB3BE25 , REFERENCE_7EA95BEF7AB3BE25 , NATIVE_33A1F4E47BE52DD8 , RUST_33A1F4E47BE52DD8 , REFERENCE_33A1F4E47BE52DD8 , NATIVE_44666FE2259B0582 , RUST_44666FE2259B0582 , REFERENCE_44666FE2259B0582 , NATIVE_52B3B9B6ED13E779 , RUST_52B3B9B6ED13E779 , REFERENCE_52B3B9B6ED13E779 , NATIVE_9332DF85C2D6A2D7 , RUST_9332DF85C2D6A2D7 , REFERENCE_9332DF85C2D6A2D7 , NATIVE_95BE67F90BAD32E9 , RUST_95BE67F90BAD32E9 , REFERENCE_95BE67F90BAD32E9 , NATIVE_98F1EB607A258962 , RUST_98F1EB607A258962 , REFERENCE_98F1EB607A258962 , NATIVE_A76E4D5F75917103 , RUST_A76E4D5F75917103 , REFERENCE_A76E4D5F75917103 , NATIVE_B04AD8DC36ED511F , RUST_B04AD8DC36ED511F , REFERENCE_B04AD8DC36ED511F , NATIVE_E0CBB8F33DA33E2D , RUST_E0CBB8F33DA33E2D , REFERENCE_E0CBB8F33DA33E2D , NATIVE_F4368D71A3C4DAFF , RUST_F4368D71A3C4DAFF , REFERENCE_F4368D71A3C4DAFF , NATIVE_F4F8D5BE28C9D678 , RUST_F4F8D5BE28C9D678 , REFERENCE_F4F8D5BE28C9D678 , RUST_11CB2161F0FE186C , REFERENCE_11CB2161F0FE186C , NATIVE_183B11A521C17D54 , RUST_183B11A521C17D54 , REFERENCE_183B11A521C17D54 , NATIVE_20B99AF464E0BD4F , RUST_20B99AF464E0BD4F , REFERENCE_20B99AF464E0BD4F , RUST_5CAA9A7D0CF3BCB8 , REFERENCE_5CAA9A7D0CF3BCB8 , NATIVE_A1D48FE04F27C3C6 , RUST_A1D48FE04F27C3C6 , REFERENCE_A1D48FE04F27C3C6 , RUST_A24FB89E4B1C7365 , REFERENCE_A24FB89E4B1C7365 , NATIVE_B6DBE833FA242E6B , RUST_B6DBE833FA242E6B , REFERENCE_B6DBE833FA242E6B] , } , } ,);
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
