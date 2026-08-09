//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_014";
regexity::regex!(
    Native0,
    "^\\$([a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*)$",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^\\$([a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*)$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^--([^-]\\S*)$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^--([^-]\\S*)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^LibreSSL (\\d\\d?)\\.(\\d\\d?)\\.(\\d\\d?)$",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^LibreSSL (\\d\\d?)\\.(\\d\\d?)\\.(\\d\\d?)$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\A (HTTP\\/(0*\\d+\\.0*\\d+)) [\\x09\\x20]+ ([0-9]{3}) [\\x09\\x20]+ ([^\\x0D\\x0A]*) \\x0D?\\x0A",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\A (HTTP\\/(0*\\d+\\.0*\\d+)) [\\x09\\x20]+ ([0-9]{3}) [\\x09\\x20]+ ([^\\x0D\\x0A]*) \\x0D?\\x0A",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^Developer-(UPGRADING.*)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^Developer-(UPGRADING.*)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^ \\[ ( [^\\]]* ) \\] \\z", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^ \\[ ( [^\\]]* ) \\] \\z", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^HTTP/(1\\.\\d)[ \\t]+(\\d+)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^HTTP/(1\\.\\d)[ \\t]+(\\d+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^border-(t|r|b|l)-(\\d+)$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^border-(t|r|b|l)-(\\d+)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^spawned ([0-9]+?)\\n(.*?)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^spawned ([0-9]+?)\\n(.*?)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^reaped ([0-9]+?)\\n(.*?)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^reaped ([0-9]+?)\\n(.*?)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^--(\\S+?)=(.*)$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^--(\\S+?)=(.*)$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^pkg:npm/(.+?)\\@", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^pkg:npm/(.+?)\\@", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^r([0-9]+)c([0-9]+)\\s*=\\s*", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^r([0-9]+)c([0-9]+)\\s*=\\s*", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^s:([0-9]+):\"(.*)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^s:([0-9]+):\"(.*)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\* ([0-9]+) FETCH (.*)$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\* ([0-9]+) FETCH (.*)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^//([^/]+)(/.+)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^//([^/]+)(/.+)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^\\\\\\\\([^\\\\]+)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^\\\\\\\\([^\\\\]+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^refs/remotes/(.+)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^refs/remotes/(.+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^Microsoft-IIS\\/(.+)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^Microsoft-IIS\\/(.+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^VERSION=(\\S+)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^VERSION=(\\S+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^multipart/(\\S+)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^multipart/(\\S+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^SOURCENAME=(\\S+)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^SOURCENAME=(\\S+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^file://(.+)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^file://(.+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^username=(.+)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^username=(.+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^Database: (.+)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^Database: (.+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^mailto:(.+)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^mailto:(.+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\Ahttps://hackage\\.haskell\\.org/package/([^/]+)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\Ahttps://hackage\\.haskell\\.org/package/([^/]+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^influx_(.+)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^influx_(.+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^&(?P<ref>[^ ]+)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^&(?P<ref>[^ ]+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^use parent (.+)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^use parent (.+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^password=(.+)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^password=(.+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\Aposts_count:(\\d+)\\z", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\Aposts_count:(\\d+)\\z", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11695usize,
        id: "c268d9bea326e5c2",
        pattern: "^\\$([a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/PhpVisitor/Reflector/ClassLikeDocblockParser.php",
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
        index: 10306usize,
        id: "c37dc3620f29325a",
        pattern: "^--([^-]\\S*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/command_line/trollop.rb",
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
        index: 10793usize,
        id: "afdaa36da25c650f",
        pattern: "^LibreSSL (\\d\\d?)\\.(\\d\\d?)\\.(\\d\\d?)$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/base/Security.php",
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
        index: 6947usize,
        id: "c5a4c2f78b471de1",
        pattern: "\\A (HTTP\\/(0*\\d+\\.0*\\d+)) [\\x09\\x20]+ ([0-9]{3}) [\\x09\\x20]+ ([^\\x0D\\x0A]*) \\x0D?\\x0A",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tiny.pm",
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
        index: 10705usize,
        id: "e999dda9d924c0f2",
        pattern: "^Developer-(UPGRADING.*)",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Pod/HTMLBatch.pm",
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
        index: 8599usize,
        id: "edf1308ac8ba8363",
        pattern: "^ \\[ ( [^\\]]* ) \\] \\z",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/lib/Mail/SpamAssassin/NetSet.pm",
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
        index: 10729usize,
        id: "495703815ad40b77",
        pattern: "^HTTP/(1\\.\\d)[ \\t]+(\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/Requests/src/Requests.php",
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
        index: 12405usize,
        id: "7c3a2ce18cf99a8c",
        pattern: "^border-(t|r|b|l)-(\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Tui/Style/TailwindStylesheet.php",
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
        index: 12851usize,
        id: "6c8f910f11f2dfa2",
        pattern: "^spawned ([0-9]+?)\\n(.*?)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/IPC/Cmd.pm",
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
        index: 12818usize,
        id: "a66a69eb53095e05",
        pattern: "^reaped ([0-9]+?)\\n(.*?)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/IPC/Cmd.pm",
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
        index: 10310usize,
        id: "b6141cb0bd569a65",
        pattern: "^--(\\S+?)=(.*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/command_line/trollop.rb",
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
        index: 12788usize,
        id: "64ce74020044c9a2",
        pattern: "^pkg:npm/(.+?)\\@",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/devel/tools/check-third-party",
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
        index: 12809usize,
        id: "9736401b10f78bf3",
        pattern: "^r([0-9]+)c([0-9]+)\\s*=\\s*",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/Spreadsheet-Read-0.48/Read.pm",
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
        index: 12836usize,
        id: "d15da59708d5647f",
        pattern: "^s:([0-9]+):\"(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/libs/upgradephp/upgrade.php",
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
        index: 11747usize,
        id: "7f074d5502ae8c40",
        pattern: "^\\* ([0-9]+) FETCH (.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 10440usize,
        id: "46fa3409d9176391",
        pattern: "^//([^/]+)(/.+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util.rb",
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
        index: 11940usize,
        id: "0ee9d769be4052b9",
        pattern: "^\\\\\\\\([^\\\\]+)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI/file/OS2.pm",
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
        index: 12822usize,
        id: "5f6c9e80f65c4d96",
        pattern: "^refs/remotes/(.+)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN.pm",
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
        index: 10804usize,
        id: "72812310e14f7406",
        pattern: "^Microsoft-IIS\\/(.+)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/SettingsServer.php",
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
        index: 10891usize,
        id: "86f55810127dae3f",
        pattern: "^VERSION=(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/po.pm",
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
        index: 12722usize,
        id: "886fc55e3b39b131",
        pattern: "^multipart/(\\S+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/pluggable.php",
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
        index: 10849usize,
        id: "b4fd94b08f30c8cb",
        pattern: "^SOURCENAME=(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/po.pm",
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
        index: 12510usize,
        id: "b5f9023c7bd9002b",
        pattern: "^file://(.+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/exceptions.rb",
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
        index: 12903usize,
        id: "ba213b3777ac9396",
        pattern: "^username=(.+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/utils/github/api.rb",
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
        index: 10701usize,
        id: "bf8452f9bd6eb434",
        pattern: "^Database: (.+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/blast_pull.pm",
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
        index: 12711usize,
        id: "d1cd609a7c6c5425",
        pattern: "^mailto:(.+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/index.php",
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
        index: 7231usize,
        id: "d83018517f14c168",
        pattern: "\\Ahttps://hackage\\.haskell\\.org/package/([^/]+)",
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
        index: 12681usize,
        id: "de0206fbdf72513c",
        pattern: "^influx_(.+)",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping.pm",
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
        index: 8713usize,
        id: "e0db4c383f69fdc3",
        pattern: "^&(?P<ref>[^ ]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Yaml/Parser.php",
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
        index: 12897usize,
        id: "e808d588eb4c899e",
        pattern: "^use parent (.+)",
        engine: "Perl Regexp",
        url: "https://github.com/beyondgrep/ack3/blob/48528db42f9b73f61b829842c4d6d0cb8fc54ced/squash",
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
        index: 12782usize,
        id: "f96157f8d7e1e691",
        pattern: "^password=(.+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/utils/github/api.rb",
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
        index: 7264usize,
        id: "0a08e1cdea4e4fed",
        pattern: "\\Aposts_count:(\\d+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
    fn setup_native_c268d9bea326e5c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C268D9BEA326E5C2,
        GROUP_NAME,
        "count_pcre_a_za_z_x7f_c268d9bea326e5c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c268d9bea326e5c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c268d9bea326e5c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c268d9bea326e5c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c268d9bea326e5c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c268d9bea326e5c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c268d9bea326e5c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c268d9bea326e5c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c268d9bea326e5c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_c268d9bea326e5c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c268d9bea326e5c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_c268d9bea326e5c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c268d9bea326e5c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c268d9bea326e5c2)]
    fn native_c268d9bea326e5c2(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c268d9bea326e5c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c268d9bea326e5c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C268D9BEA326E5C2,
        GROUP_NAME,
        "count_rust_a_za_z_x7f_c268d9bea326e5c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c268d9bea326e5c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c268d9bea326e5c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c268d9bea326e5c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c268d9bea326e5c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c268d9bea326e5c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c268d9bea326e5c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c268d9bea326e5c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c268d9bea326e5c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c268d9bea326e5c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c268d9bea326e5c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c268d9bea326e5c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c268d9bea326e5c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c268d9bea326e5c2)]
    fn rust_c268d9bea326e5c2(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c268d9bea326e5c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c268d9bea326e5c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C268D9BEA326E5C2,
        GROUP_NAME,
        "count_rust_a_za_z_x7f_c268d9bea326e5c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c268d9bea326e5c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c268d9bea326e5c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c268d9bea326e5c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c268d9bea326e5c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c268d9bea326e5c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c268d9bea326e5c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c268d9bea326e5c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c268d9bea326e5c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c268d9bea326e5c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c268d9bea326e5c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c268d9bea326e5c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c268d9bea326e5c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c268d9bea326e5c2)]
    fn reference_c268d9bea326e5c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c268d9bea326e5c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c37dc3620f29325a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C37DC3620F29325A, GROUP_NAME, "count_pcre_s_c37dc3620f29325a")]
    #[bench::empty(args = (0usize), setup = setup_native_c37dc3620f29325a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c37dc3620f29325a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c37dc3620f29325a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c37dc3620f29325a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c37dc3620f29325a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c37dc3620f29325a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c37dc3620f29325a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c37dc3620f29325a)]
    #[bench::space_run(args = (8usize), setup = setup_native_c37dc3620f29325a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c37dc3620f29325a)]
    #[bench::alternating(args = (10usize), setup = setup_native_c37dc3620f29325a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c37dc3620f29325a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c37dc3620f29325a)]
    fn native_c37dc3620f29325a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c37dc3620f29325a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c37dc3620f29325a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C37DC3620F29325A, GROUP_NAME, "count_rust_s_c37dc3620f29325a")]
    #[bench::empty(args = (0usize), setup = setup_rust_c37dc3620f29325a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c37dc3620f29325a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c37dc3620f29325a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c37dc3620f29325a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c37dc3620f29325a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c37dc3620f29325a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c37dc3620f29325a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c37dc3620f29325a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c37dc3620f29325a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c37dc3620f29325a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c37dc3620f29325a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c37dc3620f29325a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c37dc3620f29325a)]
    fn rust_c37dc3620f29325a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c37dc3620f29325a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c37dc3620f29325a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C37DC3620F29325A,
        GROUP_NAME,
        "count_rust_s_c37dc3620f29325a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c37dc3620f29325a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c37dc3620f29325a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c37dc3620f29325a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c37dc3620f29325a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c37dc3620f29325a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c37dc3620f29325a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c37dc3620f29325a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c37dc3620f29325a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c37dc3620f29325a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c37dc3620f29325a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c37dc3620f29325a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c37dc3620f29325a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c37dc3620f29325a)]
    fn reference_c37dc3620f29325a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c37dc3620f29325a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_afdaa36da25c650f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFDAA36DA25C650F,
        GROUP_NAME,
        "count_pcre_libressl_d_d_d_afdaa36da25c650f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_afdaa36da25c650f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_afdaa36da25c650f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_afdaa36da25c650f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_afdaa36da25c650f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_afdaa36da25c650f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_afdaa36da25c650f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_afdaa36da25c650f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_afdaa36da25c650f)]
    #[bench::space_run(args = (8usize), setup = setup_native_afdaa36da25c650f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_afdaa36da25c650f)]
    #[bench::alternating(args = (10usize), setup = setup_native_afdaa36da25c650f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_afdaa36da25c650f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_afdaa36da25c650f)]
    fn native_afdaa36da25c650f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_afdaa36da25c650f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afdaa36da25c650f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFDAA36DA25C650F,
        GROUP_NAME,
        "count_rust_libressl_d_d_d_afdaa36da25c650f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afdaa36da25c650f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afdaa36da25c650f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afdaa36da25c650f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afdaa36da25c650f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afdaa36da25c650f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afdaa36da25c650f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afdaa36da25c650f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afdaa36da25c650f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afdaa36da25c650f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afdaa36da25c650f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afdaa36da25c650f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afdaa36da25c650f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afdaa36da25c650f)]
    fn rust_afdaa36da25c650f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afdaa36da25c650f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afdaa36da25c650f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFDAA36DA25C650F,
        GROUP_NAME,
        "count_rust_libressl_d_d_d_afdaa36da25c650f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afdaa36da25c650f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afdaa36da25c650f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afdaa36da25c650f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afdaa36da25c650f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afdaa36da25c650f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afdaa36da25c650f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afdaa36da25c650f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afdaa36da25c650f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afdaa36da25c650f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afdaa36da25c650f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afdaa36da25c650f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afdaa36da25c650f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afdaa36da25c650f)]
    fn reference_afdaa36da25c650f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afdaa36da25c650f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5a4c2f78b471de1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5A4C2F78B471DE1,
        GROUP_NAME,
        "count_pcre_a_http_0_d_c5a4c2f78b471de1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5a4c2f78b471de1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5a4c2f78b471de1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5a4c2f78b471de1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5a4c2f78b471de1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5a4c2f78b471de1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5a4c2f78b471de1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5a4c2f78b471de1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5a4c2f78b471de1)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5a4c2f78b471de1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5a4c2f78b471de1)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5a4c2f78b471de1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5a4c2f78b471de1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5a4c2f78b471de1)]
    fn native_c5a4c2f78b471de1(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5a4c2f78b471de1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5a4c2f78b471de1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5A4C2F78B471DE1,
        GROUP_NAME,
        "count_rust_a_http_0_d_c5a4c2f78b471de1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5a4c2f78b471de1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5a4c2f78b471de1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5a4c2f78b471de1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5a4c2f78b471de1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5a4c2f78b471de1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5a4c2f78b471de1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5a4c2f78b471de1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5a4c2f78b471de1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5a4c2f78b471de1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5a4c2f78b471de1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5a4c2f78b471de1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5a4c2f78b471de1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5a4c2f78b471de1)]
    fn rust_c5a4c2f78b471de1(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5a4c2f78b471de1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5a4c2f78b471de1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5A4C2F78B471DE1,
        GROUP_NAME,
        "count_rust_a_http_0_d_c5a4c2f78b471de1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5a4c2f78b471de1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5a4c2f78b471de1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5a4c2f78b471de1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5a4c2f78b471de1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5a4c2f78b471de1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5a4c2f78b471de1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5a4c2f78b471de1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5a4c2f78b471de1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5a4c2f78b471de1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5a4c2f78b471de1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5a4c2f78b471de1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5a4c2f78b471de1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5a4c2f78b471de1)]
    fn reference_c5a4c2f78b471de1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5a4c2f78b471de1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e999dda9d924c0f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E999DDA9D924C0F2,
        GROUP_NAME,
        "count_pcre_developer_upgrading_e999dda9d924c0f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e999dda9d924c0f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e999dda9d924c0f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e999dda9d924c0f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e999dda9d924c0f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e999dda9d924c0f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e999dda9d924c0f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e999dda9d924c0f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e999dda9d924c0f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_e999dda9d924c0f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e999dda9d924c0f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_e999dda9d924c0f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e999dda9d924c0f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e999dda9d924c0f2)]
    fn native_e999dda9d924c0f2(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e999dda9d924c0f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e999dda9d924c0f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E999DDA9D924C0F2,
        GROUP_NAME,
        "count_rust_developer_upgrading_e999dda9d924c0f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e999dda9d924c0f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e999dda9d924c0f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e999dda9d924c0f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e999dda9d924c0f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e999dda9d924c0f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e999dda9d924c0f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e999dda9d924c0f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e999dda9d924c0f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e999dda9d924c0f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e999dda9d924c0f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e999dda9d924c0f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e999dda9d924c0f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e999dda9d924c0f2)]
    fn rust_e999dda9d924c0f2(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e999dda9d924c0f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e999dda9d924c0f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E999DDA9D924C0F2,
        GROUP_NAME,
        "count_rust_developer_upgrading_e999dda9d924c0f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e999dda9d924c0f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e999dda9d924c0f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e999dda9d924c0f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e999dda9d924c0f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e999dda9d924c0f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e999dda9d924c0f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e999dda9d924c0f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e999dda9d924c0f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e999dda9d924c0f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e999dda9d924c0f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e999dda9d924c0f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e999dda9d924c0f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e999dda9d924c0f2)]
    fn reference_e999dda9d924c0f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e999dda9d924c0f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_edf1308ac8ba8363(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EDF1308AC8BA8363, GROUP_NAME, "count_rust_z_edf1308ac8ba8363")]
    #[bench::empty(args = (0usize), setup = setup_rust_edf1308ac8ba8363)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_edf1308ac8ba8363)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_edf1308ac8ba8363)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_edf1308ac8ba8363)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_edf1308ac8ba8363)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_edf1308ac8ba8363)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_edf1308ac8ba8363)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_edf1308ac8ba8363)]
    #[bench::space_run(args = (8usize), setup = setup_rust_edf1308ac8ba8363)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_edf1308ac8ba8363)]
    #[bench::alternating(args = (10usize), setup = setup_rust_edf1308ac8ba8363)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_edf1308ac8ba8363)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_edf1308ac8ba8363)]
    fn rust_edf1308ac8ba8363(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_edf1308ac8ba8363"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_edf1308ac8ba8363(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDF1308AC8BA8363,
        GROUP_NAME,
        "count_rust_z_edf1308ac8ba8363"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_edf1308ac8ba8363)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_edf1308ac8ba8363)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_edf1308ac8ba8363)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_edf1308ac8ba8363)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_edf1308ac8ba8363)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_edf1308ac8ba8363)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_edf1308ac8ba8363)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_edf1308ac8ba8363)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_edf1308ac8ba8363)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_edf1308ac8ba8363)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_edf1308ac8ba8363)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_edf1308ac8ba8363)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_edf1308ac8ba8363)]
    fn reference_edf1308ac8ba8363(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_edf1308ac8ba8363"
        );
        std::hint::black_box(result)
    }
    fn setup_native_495703815ad40b77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_495703815AD40B77,
        GROUP_NAME,
        "count_pcre_http_1_d_t_495703815ad40b77"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_495703815ad40b77)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_495703815ad40b77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_495703815ad40b77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_495703815ad40b77)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_495703815ad40b77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_495703815ad40b77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_495703815ad40b77)]
    #[bench::zero_run(args = (7usize), setup = setup_native_495703815ad40b77)]
    #[bench::space_run(args = (8usize), setup = setup_native_495703815ad40b77)]
    #[bench::newline_run(args = (9usize), setup = setup_native_495703815ad40b77)]
    #[bench::alternating(args = (10usize), setup = setup_native_495703815ad40b77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_495703815ad40b77)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_495703815ad40b77)]
    fn native_495703815ad40b77(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_495703815ad40b77"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_495703815ad40b77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_495703815AD40B77,
        GROUP_NAME,
        "count_rust_http_1_d_t_495703815ad40b77"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_495703815ad40b77)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_495703815ad40b77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_495703815ad40b77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_495703815ad40b77)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_495703815ad40b77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_495703815ad40b77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_495703815ad40b77)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_495703815ad40b77)]
    #[bench::space_run(args = (8usize), setup = setup_rust_495703815ad40b77)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_495703815ad40b77)]
    #[bench::alternating(args = (10usize), setup = setup_rust_495703815ad40b77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_495703815ad40b77)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_495703815ad40b77)]
    fn rust_495703815ad40b77(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_495703815ad40b77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_495703815ad40b77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_495703815AD40B77,
        GROUP_NAME,
        "count_rust_http_1_d_t_495703815ad40b77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_495703815ad40b77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_495703815ad40b77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_495703815ad40b77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_495703815ad40b77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_495703815ad40b77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_495703815ad40b77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_495703815ad40b77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_495703815ad40b77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_495703815ad40b77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_495703815ad40b77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_495703815ad40b77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_495703815ad40b77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_495703815ad40b77)]
    fn reference_495703815ad40b77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_495703815ad40b77"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c3a2ce18cf99a8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C3A2CE18CF99A8C,
        GROUP_NAME,
        "count_pcre_border_t_r_b_7c3a2ce18cf99a8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c3a2ce18cf99a8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c3a2ce18cf99a8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c3a2ce18cf99a8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c3a2ce18cf99a8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c3a2ce18cf99a8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c3a2ce18cf99a8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c3a2ce18cf99a8c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c3a2ce18cf99a8c)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c3a2ce18cf99a8c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c3a2ce18cf99a8c)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c3a2ce18cf99a8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c3a2ce18cf99a8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c3a2ce18cf99a8c)]
    fn native_7c3a2ce18cf99a8c(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c3a2ce18cf99a8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c3a2ce18cf99a8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C3A2CE18CF99A8C,
        GROUP_NAME,
        "count_rust_border_t_r_b_7c3a2ce18cf99a8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c3a2ce18cf99a8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c3a2ce18cf99a8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c3a2ce18cf99a8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c3a2ce18cf99a8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c3a2ce18cf99a8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c3a2ce18cf99a8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c3a2ce18cf99a8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c3a2ce18cf99a8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c3a2ce18cf99a8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c3a2ce18cf99a8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c3a2ce18cf99a8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c3a2ce18cf99a8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c3a2ce18cf99a8c)]
    fn rust_7c3a2ce18cf99a8c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c3a2ce18cf99a8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c3a2ce18cf99a8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C3A2CE18CF99A8C,
        GROUP_NAME,
        "count_rust_border_t_r_b_7c3a2ce18cf99a8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c3a2ce18cf99a8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c3a2ce18cf99a8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c3a2ce18cf99a8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c3a2ce18cf99a8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c3a2ce18cf99a8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c3a2ce18cf99a8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c3a2ce18cf99a8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c3a2ce18cf99a8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c3a2ce18cf99a8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c3a2ce18cf99a8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c3a2ce18cf99a8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c3a2ce18cf99a8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c3a2ce18cf99a8c)]
    fn reference_7c3a2ce18cf99a8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c3a2ce18cf99a8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c8f910f11f2dfa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C8F910F11F2DFA2,
        GROUP_NAME,
        "count_rust_spawned_0_9_n_6c8f910f11f2dfa2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c8f910f11f2dfa2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c8f910f11f2dfa2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c8f910f11f2dfa2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c8f910f11f2dfa2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c8f910f11f2dfa2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c8f910f11f2dfa2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c8f910f11f2dfa2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c8f910f11f2dfa2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c8f910f11f2dfa2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c8f910f11f2dfa2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c8f910f11f2dfa2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c8f910f11f2dfa2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c8f910f11f2dfa2)]
    fn rust_6c8f910f11f2dfa2(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c8f910f11f2dfa2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c8f910f11f2dfa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C8F910F11F2DFA2,
        GROUP_NAME,
        "count_rust_spawned_0_9_n_6c8f910f11f2dfa2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c8f910f11f2dfa2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c8f910f11f2dfa2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c8f910f11f2dfa2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c8f910f11f2dfa2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c8f910f11f2dfa2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c8f910f11f2dfa2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c8f910f11f2dfa2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c8f910f11f2dfa2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c8f910f11f2dfa2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c8f910f11f2dfa2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c8f910f11f2dfa2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c8f910f11f2dfa2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c8f910f11f2dfa2)]
    fn reference_6c8f910f11f2dfa2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c8f910f11f2dfa2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a66a69eb53095e05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A66A69EB53095E05,
        GROUP_NAME,
        "count_rust_reaped_0_9_n_a66a69eb53095e05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a66a69eb53095e05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a66a69eb53095e05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a66a69eb53095e05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a66a69eb53095e05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a66a69eb53095e05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a66a69eb53095e05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a66a69eb53095e05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a66a69eb53095e05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a66a69eb53095e05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a66a69eb53095e05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a66a69eb53095e05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a66a69eb53095e05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a66a69eb53095e05)]
    fn rust_a66a69eb53095e05(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a66a69eb53095e05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a66a69eb53095e05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A66A69EB53095E05,
        GROUP_NAME,
        "count_rust_reaped_0_9_n_a66a69eb53095e05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a66a69eb53095e05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a66a69eb53095e05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a66a69eb53095e05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a66a69eb53095e05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a66a69eb53095e05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a66a69eb53095e05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a66a69eb53095e05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a66a69eb53095e05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a66a69eb53095e05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a66a69eb53095e05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a66a69eb53095e05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a66a69eb53095e05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a66a69eb53095e05)]
    fn reference_a66a69eb53095e05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a66a69eb53095e05"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6141cb0bd569a65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B6141CB0BD569A65, GROUP_NAME, "count_pcre_s_b6141cb0bd569a65")]
    #[bench::empty(args = (0usize), setup = setup_native_b6141cb0bd569a65)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6141cb0bd569a65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6141cb0bd569a65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6141cb0bd569a65)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6141cb0bd569a65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6141cb0bd569a65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6141cb0bd569a65)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6141cb0bd569a65)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6141cb0bd569a65)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6141cb0bd569a65)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6141cb0bd569a65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6141cb0bd569a65)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6141cb0bd569a65)]
    fn native_b6141cb0bd569a65(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6141cb0bd569a65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6141cb0bd569a65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B6141CB0BD569A65, GROUP_NAME, "count_rust_s_b6141cb0bd569a65")]
    #[bench::empty(args = (0usize), setup = setup_rust_b6141cb0bd569a65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6141cb0bd569a65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6141cb0bd569a65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6141cb0bd569a65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6141cb0bd569a65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6141cb0bd569a65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6141cb0bd569a65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6141cb0bd569a65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6141cb0bd569a65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6141cb0bd569a65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6141cb0bd569a65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6141cb0bd569a65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6141cb0bd569a65)]
    fn rust_b6141cb0bd569a65(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6141cb0bd569a65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6141cb0bd569a65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6141CB0BD569A65,
        GROUP_NAME,
        "count_rust_s_b6141cb0bd569a65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6141cb0bd569a65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6141cb0bd569a65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6141cb0bd569a65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6141cb0bd569a65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6141cb0bd569a65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6141cb0bd569a65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6141cb0bd569a65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6141cb0bd569a65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6141cb0bd569a65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6141cb0bd569a65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6141cb0bd569a65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6141cb0bd569a65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6141cb0bd569a65)]
    fn reference_b6141cb0bd569a65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6141cb0bd569a65"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64ce74020044c9a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64CE74020044C9A2,
        GROUP_NAME,
        "count_pcre_pkg_npm_64ce74020044c9a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64ce74020044c9a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64ce74020044c9a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64ce74020044c9a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64ce74020044c9a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64ce74020044c9a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64ce74020044c9a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64ce74020044c9a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64ce74020044c9a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_64ce74020044c9a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64ce74020044c9a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_64ce74020044c9a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64ce74020044c9a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64ce74020044c9a2)]
    fn native_64ce74020044c9a2(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64ce74020044c9a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64ce74020044c9a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64CE74020044C9A2,
        GROUP_NAME,
        "count_rust_pkg_npm_64ce74020044c9a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64ce74020044c9a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64ce74020044c9a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64ce74020044c9a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64ce74020044c9a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64ce74020044c9a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64ce74020044c9a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64ce74020044c9a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64ce74020044c9a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64ce74020044c9a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64ce74020044c9a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64ce74020044c9a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64ce74020044c9a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64ce74020044c9a2)]
    fn rust_64ce74020044c9a2(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64ce74020044c9a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64ce74020044c9a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64CE74020044C9A2,
        GROUP_NAME,
        "count_rust_pkg_npm_64ce74020044c9a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64ce74020044c9a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64ce74020044c9a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64ce74020044c9a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64ce74020044c9a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64ce74020044c9a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64ce74020044c9a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64ce74020044c9a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64ce74020044c9a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64ce74020044c9a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64ce74020044c9a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64ce74020044c9a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64ce74020044c9a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64ce74020044c9a2)]
    fn reference_64ce74020044c9a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64ce74020044c9a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9736401b10f78bf3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9736401B10F78BF3,
        GROUP_NAME,
        "count_pcre_r_0_9_c_9736401b10f78bf3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9736401b10f78bf3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9736401b10f78bf3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9736401b10f78bf3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9736401b10f78bf3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9736401b10f78bf3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9736401b10f78bf3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9736401b10f78bf3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9736401b10f78bf3)]
    #[bench::space_run(args = (8usize), setup = setup_native_9736401b10f78bf3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9736401b10f78bf3)]
    #[bench::alternating(args = (10usize), setup = setup_native_9736401b10f78bf3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9736401b10f78bf3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9736401b10f78bf3)]
    fn native_9736401b10f78bf3(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9736401b10f78bf3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9736401b10f78bf3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9736401B10F78BF3,
        GROUP_NAME,
        "count_rust_r_0_9_c_9736401b10f78bf3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9736401b10f78bf3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9736401b10f78bf3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9736401b10f78bf3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9736401b10f78bf3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9736401b10f78bf3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9736401b10f78bf3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9736401b10f78bf3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9736401b10f78bf3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9736401b10f78bf3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9736401b10f78bf3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9736401b10f78bf3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9736401b10f78bf3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9736401b10f78bf3)]
    fn rust_9736401b10f78bf3(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9736401b10f78bf3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9736401b10f78bf3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9736401B10F78BF3,
        GROUP_NAME,
        "count_rust_r_0_9_c_9736401b10f78bf3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9736401b10f78bf3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9736401b10f78bf3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9736401b10f78bf3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9736401b10f78bf3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9736401b10f78bf3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9736401b10f78bf3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9736401b10f78bf3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9736401b10f78bf3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9736401b10f78bf3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9736401b10f78bf3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9736401b10f78bf3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9736401b10f78bf3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9736401b10f78bf3)]
    fn reference_9736401b10f78bf3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9736401b10f78bf3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d15da59708d5647f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D15DA59708D5647F,
        GROUP_NAME,
        "count_pcre_s_0_9_d15da59708d5647f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d15da59708d5647f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d15da59708d5647f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d15da59708d5647f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d15da59708d5647f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d15da59708d5647f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d15da59708d5647f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d15da59708d5647f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d15da59708d5647f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d15da59708d5647f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d15da59708d5647f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d15da59708d5647f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d15da59708d5647f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d15da59708d5647f)]
    fn native_d15da59708d5647f(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d15da59708d5647f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d15da59708d5647f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D15DA59708D5647F, GROUP_NAME, "count_rust_s_0_9_d15da59708d5647f")]
    #[bench::empty(args = (0usize), setup = setup_rust_d15da59708d5647f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d15da59708d5647f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d15da59708d5647f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d15da59708d5647f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d15da59708d5647f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d15da59708d5647f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d15da59708d5647f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d15da59708d5647f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d15da59708d5647f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d15da59708d5647f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d15da59708d5647f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d15da59708d5647f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d15da59708d5647f)]
    fn rust_d15da59708d5647f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d15da59708d5647f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d15da59708d5647f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D15DA59708D5647F,
        GROUP_NAME,
        "count_rust_s_0_9_d15da59708d5647f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d15da59708d5647f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d15da59708d5647f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d15da59708d5647f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d15da59708d5647f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d15da59708d5647f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d15da59708d5647f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d15da59708d5647f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d15da59708d5647f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d15da59708d5647f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d15da59708d5647f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d15da59708d5647f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d15da59708d5647f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d15da59708d5647f)]
    fn reference_d15da59708d5647f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d15da59708d5647f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f074d5502ae8c40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F074D5502AE8C40,
        GROUP_NAME,
        "count_pcre_0_9_fetch_7f074d5502ae8c40"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f074d5502ae8c40)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f074d5502ae8c40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f074d5502ae8c40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f074d5502ae8c40)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f074d5502ae8c40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f074d5502ae8c40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f074d5502ae8c40)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f074d5502ae8c40)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f074d5502ae8c40)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f074d5502ae8c40)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f074d5502ae8c40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f074d5502ae8c40)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f074d5502ae8c40)]
    fn native_7f074d5502ae8c40(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f074d5502ae8c40"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f074d5502ae8c40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F074D5502AE8C40,
        GROUP_NAME,
        "count_rust_0_9_fetch_7f074d5502ae8c40"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f074d5502ae8c40)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f074d5502ae8c40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f074d5502ae8c40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f074d5502ae8c40)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f074d5502ae8c40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f074d5502ae8c40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f074d5502ae8c40)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f074d5502ae8c40)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f074d5502ae8c40)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f074d5502ae8c40)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f074d5502ae8c40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f074d5502ae8c40)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f074d5502ae8c40)]
    fn rust_7f074d5502ae8c40(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f074d5502ae8c40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f074d5502ae8c40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F074D5502AE8C40,
        GROUP_NAME,
        "count_rust_0_9_fetch_7f074d5502ae8c40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f074d5502ae8c40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f074d5502ae8c40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f074d5502ae8c40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f074d5502ae8c40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f074d5502ae8c40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f074d5502ae8c40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f074d5502ae8c40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f074d5502ae8c40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f074d5502ae8c40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f074d5502ae8c40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f074d5502ae8c40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f074d5502ae8c40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f074d5502ae8c40)]
    fn reference_7f074d5502ae8c40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f074d5502ae8c40"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46fa3409d9176391(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46FA3409D9176391,
        GROUP_NAME,
        "count_pcre_pattern_46fa3409d9176391"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46fa3409d9176391)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46fa3409d9176391)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46fa3409d9176391)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46fa3409d9176391)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46fa3409d9176391)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46fa3409d9176391)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46fa3409d9176391)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46fa3409d9176391)]
    #[bench::space_run(args = (8usize), setup = setup_native_46fa3409d9176391)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46fa3409d9176391)]
    #[bench::alternating(args = (10usize), setup = setup_native_46fa3409d9176391)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46fa3409d9176391)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46fa3409d9176391)]
    fn native_46fa3409d9176391(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46fa3409d9176391"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46fa3409d9176391(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46FA3409D9176391,
        GROUP_NAME,
        "count_rust_pattern_46fa3409d9176391"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46fa3409d9176391)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46fa3409d9176391)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46fa3409d9176391)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46fa3409d9176391)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46fa3409d9176391)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46fa3409d9176391)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46fa3409d9176391)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46fa3409d9176391)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46fa3409d9176391)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46fa3409d9176391)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46fa3409d9176391)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46fa3409d9176391)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46fa3409d9176391)]
    fn rust_46fa3409d9176391(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46fa3409d9176391"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46fa3409d9176391(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46FA3409D9176391,
        GROUP_NAME,
        "count_rust_pattern_46fa3409d9176391"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46fa3409d9176391)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46fa3409d9176391)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46fa3409d9176391)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46fa3409d9176391)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46fa3409d9176391)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46fa3409d9176391)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46fa3409d9176391)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46fa3409d9176391)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46fa3409d9176391)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46fa3409d9176391)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46fa3409d9176391)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46fa3409d9176391)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46fa3409d9176391)]
    fn reference_46fa3409d9176391(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46fa3409d9176391"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ee9d769be4052b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EE9D769BE4052B9,
        GROUP_NAME,
        "count_pcre_pattern_0ee9d769be4052b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ee9d769be4052b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ee9d769be4052b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ee9d769be4052b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ee9d769be4052b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ee9d769be4052b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ee9d769be4052b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ee9d769be4052b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ee9d769be4052b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ee9d769be4052b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ee9d769be4052b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ee9d769be4052b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ee9d769be4052b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ee9d769be4052b9)]
    fn native_0ee9d769be4052b9(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ee9d769be4052b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ee9d769be4052b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EE9D769BE4052B9,
        GROUP_NAME,
        "count_rust_pattern_0ee9d769be4052b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ee9d769be4052b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ee9d769be4052b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ee9d769be4052b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ee9d769be4052b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ee9d769be4052b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ee9d769be4052b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ee9d769be4052b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ee9d769be4052b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ee9d769be4052b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ee9d769be4052b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ee9d769be4052b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ee9d769be4052b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ee9d769be4052b9)]
    fn rust_0ee9d769be4052b9(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ee9d769be4052b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ee9d769be4052b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EE9D769BE4052B9,
        GROUP_NAME,
        "count_rust_pattern_0ee9d769be4052b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ee9d769be4052b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ee9d769be4052b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ee9d769be4052b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ee9d769be4052b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ee9d769be4052b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ee9d769be4052b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ee9d769be4052b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ee9d769be4052b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ee9d769be4052b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ee9d769be4052b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ee9d769be4052b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ee9d769be4052b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ee9d769be4052b9)]
    fn reference_0ee9d769be4052b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ee9d769be4052b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f6c9e80f65c4d96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F6C9E80F65C4D96,
        GROUP_NAME,
        "count_pcre_refs_remotes_5f6c9e80f65c4d96"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f6c9e80f65c4d96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f6c9e80f65c4d96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f6c9e80f65c4d96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f6c9e80f65c4d96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f6c9e80f65c4d96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f6c9e80f65c4d96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f6c9e80f65c4d96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f6c9e80f65c4d96)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f6c9e80f65c4d96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f6c9e80f65c4d96)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f6c9e80f65c4d96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f6c9e80f65c4d96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f6c9e80f65c4d96)]
    fn native_5f6c9e80f65c4d96(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f6c9e80f65c4d96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f6c9e80f65c4d96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F6C9E80F65C4D96,
        GROUP_NAME,
        "count_rust_refs_remotes_5f6c9e80f65c4d96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f6c9e80f65c4d96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f6c9e80f65c4d96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f6c9e80f65c4d96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f6c9e80f65c4d96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f6c9e80f65c4d96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f6c9e80f65c4d96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f6c9e80f65c4d96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f6c9e80f65c4d96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f6c9e80f65c4d96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f6c9e80f65c4d96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f6c9e80f65c4d96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f6c9e80f65c4d96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f6c9e80f65c4d96)]
    fn rust_5f6c9e80f65c4d96(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f6c9e80f65c4d96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f6c9e80f65c4d96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F6C9E80F65C4D96,
        GROUP_NAME,
        "count_rust_refs_remotes_5f6c9e80f65c4d96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f6c9e80f65c4d96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f6c9e80f65c4d96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f6c9e80f65c4d96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f6c9e80f65c4d96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f6c9e80f65c4d96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f6c9e80f65c4d96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f6c9e80f65c4d96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f6c9e80f65c4d96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f6c9e80f65c4d96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f6c9e80f65c4d96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f6c9e80f65c4d96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f6c9e80f65c4d96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f6c9e80f65c4d96)]
    fn reference_5f6c9e80f65c4d96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f6c9e80f65c4d96"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72812310e14f7406(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72812310E14F7406,
        GROUP_NAME,
        "count_pcre_microsoft_iis_72812310e14f7406"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72812310e14f7406)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72812310e14f7406)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72812310e14f7406)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72812310e14f7406)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72812310e14f7406)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72812310e14f7406)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72812310e14f7406)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72812310e14f7406)]
    #[bench::space_run(args = (8usize), setup = setup_native_72812310e14f7406)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72812310e14f7406)]
    #[bench::alternating(args = (10usize), setup = setup_native_72812310e14f7406)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72812310e14f7406)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72812310e14f7406)]
    fn native_72812310e14f7406(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72812310e14f7406"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72812310e14f7406(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72812310E14F7406,
        GROUP_NAME,
        "count_rust_microsoft_iis_72812310e14f7406"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72812310e14f7406)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72812310e14f7406)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72812310e14f7406)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72812310e14f7406)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72812310e14f7406)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72812310e14f7406)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72812310e14f7406)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72812310e14f7406)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72812310e14f7406)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72812310e14f7406)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72812310e14f7406)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72812310e14f7406)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72812310e14f7406)]
    fn rust_72812310e14f7406(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72812310e14f7406"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72812310e14f7406(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72812310E14F7406,
        GROUP_NAME,
        "count_rust_microsoft_iis_72812310e14f7406"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72812310e14f7406)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72812310e14f7406)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72812310e14f7406)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72812310e14f7406)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72812310e14f7406)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72812310e14f7406)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72812310e14f7406)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72812310e14f7406)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72812310e14f7406)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72812310e14f7406)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72812310e14f7406)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72812310e14f7406)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72812310e14f7406)]
    fn reference_72812310e14f7406(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72812310e14f7406"
        );
        std::hint::black_box(result)
    }
    fn setup_native_86f55810127dae3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_86F55810127DAE3F,
        GROUP_NAME,
        "count_pcre_version_s_86f55810127dae3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_86f55810127dae3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86f55810127dae3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86f55810127dae3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86f55810127dae3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86f55810127dae3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86f55810127dae3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86f55810127dae3f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86f55810127dae3f)]
    #[bench::space_run(args = (8usize), setup = setup_native_86f55810127dae3f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86f55810127dae3f)]
    #[bench::alternating(args = (10usize), setup = setup_native_86f55810127dae3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86f55810127dae3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86f55810127dae3f)]
    fn native_86f55810127dae3f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86f55810127dae3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86f55810127dae3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86F55810127DAE3F,
        GROUP_NAME,
        "count_rust_version_s_86f55810127dae3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86f55810127dae3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86f55810127dae3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86f55810127dae3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86f55810127dae3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86f55810127dae3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86f55810127dae3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86f55810127dae3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86f55810127dae3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86f55810127dae3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86f55810127dae3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86f55810127dae3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86f55810127dae3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86f55810127dae3f)]
    fn rust_86f55810127dae3f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86f55810127dae3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86f55810127dae3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86F55810127DAE3F,
        GROUP_NAME,
        "count_rust_version_s_86f55810127dae3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86f55810127dae3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86f55810127dae3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86f55810127dae3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86f55810127dae3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86f55810127dae3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86f55810127dae3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86f55810127dae3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86f55810127dae3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86f55810127dae3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86f55810127dae3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86f55810127dae3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86f55810127dae3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86f55810127dae3f)]
    fn reference_86f55810127dae3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86f55810127dae3f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_886fc55e3b39b131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_886FC55E3B39B131,
        GROUP_NAME,
        "count_pcre_multipart_s_886fc55e3b39b131"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_886fc55e3b39b131)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_886fc55e3b39b131)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_886fc55e3b39b131)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_886fc55e3b39b131)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_886fc55e3b39b131)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_886fc55e3b39b131)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_886fc55e3b39b131)]
    #[bench::zero_run(args = (7usize), setup = setup_native_886fc55e3b39b131)]
    #[bench::space_run(args = (8usize), setup = setup_native_886fc55e3b39b131)]
    #[bench::newline_run(args = (9usize), setup = setup_native_886fc55e3b39b131)]
    #[bench::alternating(args = (10usize), setup = setup_native_886fc55e3b39b131)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_886fc55e3b39b131)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_886fc55e3b39b131)]
    fn native_886fc55e3b39b131(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_886fc55e3b39b131"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_886fc55e3b39b131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_886FC55E3B39B131,
        GROUP_NAME,
        "count_rust_multipart_s_886fc55e3b39b131"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_886fc55e3b39b131)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_886fc55e3b39b131)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_886fc55e3b39b131)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_886fc55e3b39b131)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_886fc55e3b39b131)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_886fc55e3b39b131)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_886fc55e3b39b131)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_886fc55e3b39b131)]
    #[bench::space_run(args = (8usize), setup = setup_rust_886fc55e3b39b131)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_886fc55e3b39b131)]
    #[bench::alternating(args = (10usize), setup = setup_rust_886fc55e3b39b131)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_886fc55e3b39b131)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_886fc55e3b39b131)]
    fn rust_886fc55e3b39b131(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_886fc55e3b39b131"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_886fc55e3b39b131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_886FC55E3B39B131,
        GROUP_NAME,
        "count_rust_multipart_s_886fc55e3b39b131"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_886fc55e3b39b131)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_886fc55e3b39b131)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_886fc55e3b39b131)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_886fc55e3b39b131)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_886fc55e3b39b131)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_886fc55e3b39b131)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_886fc55e3b39b131)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_886fc55e3b39b131)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_886fc55e3b39b131)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_886fc55e3b39b131)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_886fc55e3b39b131)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_886fc55e3b39b131)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_886fc55e3b39b131)]
    fn reference_886fc55e3b39b131(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_886fc55e3b39b131"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b4fd94b08f30c8cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B4FD94B08F30C8CB,
        GROUP_NAME,
        "count_pcre_sourcename_s_b4fd94b08f30c8cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b4fd94b08f30c8cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b4fd94b08f30c8cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b4fd94b08f30c8cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b4fd94b08f30c8cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b4fd94b08f30c8cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b4fd94b08f30c8cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b4fd94b08f30c8cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b4fd94b08f30c8cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_b4fd94b08f30c8cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b4fd94b08f30c8cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_b4fd94b08f30c8cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b4fd94b08f30c8cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b4fd94b08f30c8cb)]
    fn native_b4fd94b08f30c8cb(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b4fd94b08f30c8cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4fd94b08f30c8cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4FD94B08F30C8CB,
        GROUP_NAME,
        "count_rust_sourcename_s_b4fd94b08f30c8cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4fd94b08f30c8cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4fd94b08f30c8cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4fd94b08f30c8cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4fd94b08f30c8cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4fd94b08f30c8cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4fd94b08f30c8cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4fd94b08f30c8cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4fd94b08f30c8cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4fd94b08f30c8cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4fd94b08f30c8cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4fd94b08f30c8cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4fd94b08f30c8cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4fd94b08f30c8cb)]
    fn rust_b4fd94b08f30c8cb(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4fd94b08f30c8cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4fd94b08f30c8cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4FD94B08F30C8CB,
        GROUP_NAME,
        "count_rust_sourcename_s_b4fd94b08f30c8cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4fd94b08f30c8cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4fd94b08f30c8cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4fd94b08f30c8cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4fd94b08f30c8cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4fd94b08f30c8cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4fd94b08f30c8cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4fd94b08f30c8cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4fd94b08f30c8cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4fd94b08f30c8cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4fd94b08f30c8cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4fd94b08f30c8cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4fd94b08f30c8cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4fd94b08f30c8cb)]
    fn reference_b4fd94b08f30c8cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4fd94b08f30c8cb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5f9023c7bd9002b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5F9023C7BD9002B,
        GROUP_NAME,
        "count_pcre_file_b5f9023c7bd9002b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5f9023c7bd9002b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5f9023c7bd9002b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5f9023c7bd9002b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5f9023c7bd9002b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5f9023c7bd9002b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5f9023c7bd9002b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5f9023c7bd9002b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5f9023c7bd9002b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5f9023c7bd9002b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5f9023c7bd9002b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5f9023c7bd9002b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5f9023c7bd9002b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5f9023c7bd9002b)]
    fn native_b5f9023c7bd9002b(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5f9023c7bd9002b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5f9023c7bd9002b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B5F9023C7BD9002B, GROUP_NAME, "count_rust_file_b5f9023c7bd9002b")]
    #[bench::empty(args = (0usize), setup = setup_rust_b5f9023c7bd9002b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5f9023c7bd9002b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5f9023c7bd9002b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5f9023c7bd9002b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5f9023c7bd9002b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5f9023c7bd9002b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5f9023c7bd9002b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5f9023c7bd9002b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5f9023c7bd9002b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5f9023c7bd9002b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5f9023c7bd9002b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5f9023c7bd9002b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5f9023c7bd9002b)]
    fn rust_b5f9023c7bd9002b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5f9023c7bd9002b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5f9023c7bd9002b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5F9023C7BD9002B,
        GROUP_NAME,
        "count_rust_file_b5f9023c7bd9002b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5f9023c7bd9002b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5f9023c7bd9002b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5f9023c7bd9002b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5f9023c7bd9002b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5f9023c7bd9002b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5f9023c7bd9002b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5f9023c7bd9002b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5f9023c7bd9002b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5f9023c7bd9002b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5f9023c7bd9002b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5f9023c7bd9002b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5f9023c7bd9002b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5f9023c7bd9002b)]
    fn reference_b5f9023c7bd9002b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5f9023c7bd9002b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba213b3777ac9396(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA213B3777AC9396,
        GROUP_NAME,
        "count_pcre_username_ba213b3777ac9396"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba213b3777ac9396)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba213b3777ac9396)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba213b3777ac9396)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba213b3777ac9396)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba213b3777ac9396)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba213b3777ac9396)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba213b3777ac9396)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba213b3777ac9396)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba213b3777ac9396)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba213b3777ac9396)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba213b3777ac9396)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba213b3777ac9396)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba213b3777ac9396)]
    fn native_ba213b3777ac9396(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba213b3777ac9396"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba213b3777ac9396(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA213B3777AC9396,
        GROUP_NAME,
        "count_rust_username_ba213b3777ac9396"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba213b3777ac9396)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba213b3777ac9396)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba213b3777ac9396)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba213b3777ac9396)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba213b3777ac9396)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba213b3777ac9396)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba213b3777ac9396)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba213b3777ac9396)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba213b3777ac9396)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba213b3777ac9396)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba213b3777ac9396)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba213b3777ac9396)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba213b3777ac9396)]
    fn rust_ba213b3777ac9396(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba213b3777ac9396"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba213b3777ac9396(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA213B3777AC9396,
        GROUP_NAME,
        "count_rust_username_ba213b3777ac9396"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba213b3777ac9396)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba213b3777ac9396)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba213b3777ac9396)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba213b3777ac9396)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba213b3777ac9396)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba213b3777ac9396)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba213b3777ac9396)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba213b3777ac9396)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba213b3777ac9396)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba213b3777ac9396)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba213b3777ac9396)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba213b3777ac9396)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba213b3777ac9396)]
    fn reference_ba213b3777ac9396(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba213b3777ac9396"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf8452f9bd6eb434(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF8452F9BD6EB434,
        GROUP_NAME,
        "count_pcre_database_bf8452f9bd6eb434"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf8452f9bd6eb434)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf8452f9bd6eb434)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf8452f9bd6eb434)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf8452f9bd6eb434)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf8452f9bd6eb434)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf8452f9bd6eb434)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf8452f9bd6eb434)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf8452f9bd6eb434)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf8452f9bd6eb434)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf8452f9bd6eb434)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf8452f9bd6eb434)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf8452f9bd6eb434)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf8452f9bd6eb434)]
    fn native_bf8452f9bd6eb434(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf8452f9bd6eb434"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf8452f9bd6eb434(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF8452F9BD6EB434,
        GROUP_NAME,
        "count_rust_database_bf8452f9bd6eb434"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf8452f9bd6eb434)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf8452f9bd6eb434)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf8452f9bd6eb434)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf8452f9bd6eb434)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf8452f9bd6eb434)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf8452f9bd6eb434)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf8452f9bd6eb434)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf8452f9bd6eb434)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf8452f9bd6eb434)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf8452f9bd6eb434)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf8452f9bd6eb434)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf8452f9bd6eb434)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf8452f9bd6eb434)]
    fn rust_bf8452f9bd6eb434(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf8452f9bd6eb434"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf8452f9bd6eb434(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF8452F9BD6EB434,
        GROUP_NAME,
        "count_rust_database_bf8452f9bd6eb434"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf8452f9bd6eb434)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf8452f9bd6eb434)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf8452f9bd6eb434)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf8452f9bd6eb434)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf8452f9bd6eb434)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf8452f9bd6eb434)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf8452f9bd6eb434)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf8452f9bd6eb434)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf8452f9bd6eb434)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf8452f9bd6eb434)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf8452f9bd6eb434)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf8452f9bd6eb434)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf8452f9bd6eb434)]
    fn reference_bf8452f9bd6eb434(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf8452f9bd6eb434"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d1cd609a7c6c5425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D1CD609A7C6C5425,
        GROUP_NAME,
        "count_pcre_mailto_d1cd609a7c6c5425"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d1cd609a7c6c5425)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d1cd609a7c6c5425)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d1cd609a7c6c5425)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d1cd609a7c6c5425)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d1cd609a7c6c5425)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d1cd609a7c6c5425)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d1cd609a7c6c5425)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d1cd609a7c6c5425)]
    #[bench::space_run(args = (8usize), setup = setup_native_d1cd609a7c6c5425)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d1cd609a7c6c5425)]
    #[bench::alternating(args = (10usize), setup = setup_native_d1cd609a7c6c5425)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d1cd609a7c6c5425)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d1cd609a7c6c5425)]
    fn native_d1cd609a7c6c5425(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d1cd609a7c6c5425"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1cd609a7c6c5425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1CD609A7C6C5425,
        GROUP_NAME,
        "count_rust_mailto_d1cd609a7c6c5425"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1cd609a7c6c5425)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1cd609a7c6c5425)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1cd609a7c6c5425)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1cd609a7c6c5425)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1cd609a7c6c5425)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1cd609a7c6c5425)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1cd609a7c6c5425)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1cd609a7c6c5425)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1cd609a7c6c5425)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1cd609a7c6c5425)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1cd609a7c6c5425)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1cd609a7c6c5425)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1cd609a7c6c5425)]
    fn rust_d1cd609a7c6c5425(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1cd609a7c6c5425"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1cd609a7c6c5425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1CD609A7C6C5425,
        GROUP_NAME,
        "count_rust_mailto_d1cd609a7c6c5425"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1cd609a7c6c5425)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1cd609a7c6c5425)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1cd609a7c6c5425)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1cd609a7c6c5425)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1cd609a7c6c5425)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1cd609a7c6c5425)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1cd609a7c6c5425)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1cd609a7c6c5425)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1cd609a7c6c5425)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1cd609a7c6c5425)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1cd609a7c6c5425)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1cd609a7c6c5425)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1cd609a7c6c5425)]
    fn reference_d1cd609a7c6c5425(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1cd609a7c6c5425"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d83018517f14c168(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D83018517F14C168,
        GROUP_NAME,
        "count_pcre_ahttps_hackage_haskell_org_d83018517f14c168"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d83018517f14c168)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d83018517f14c168)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d83018517f14c168)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d83018517f14c168)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d83018517f14c168)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d83018517f14c168)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d83018517f14c168)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d83018517f14c168)]
    #[bench::space_run(args = (8usize), setup = setup_native_d83018517f14c168)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d83018517f14c168)]
    #[bench::alternating(args = (10usize), setup = setup_native_d83018517f14c168)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d83018517f14c168)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d83018517f14c168)]
    fn native_d83018517f14c168(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d83018517f14c168"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d83018517f14c168(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D83018517F14C168,
        GROUP_NAME,
        "count_rust_ahttps_hackage_haskell_org_d83018517f14c168"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d83018517f14c168)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d83018517f14c168)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d83018517f14c168)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d83018517f14c168)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d83018517f14c168)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d83018517f14c168)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d83018517f14c168)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d83018517f14c168)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d83018517f14c168)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d83018517f14c168)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d83018517f14c168)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d83018517f14c168)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d83018517f14c168)]
    fn rust_d83018517f14c168(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d83018517f14c168"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d83018517f14c168(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D83018517F14C168,
        GROUP_NAME,
        "count_rust_ahttps_hackage_haskell_org_d83018517f14c168"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d83018517f14c168)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d83018517f14c168)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d83018517f14c168)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d83018517f14c168)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d83018517f14c168)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d83018517f14c168)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d83018517f14c168)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d83018517f14c168)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d83018517f14c168)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d83018517f14c168)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d83018517f14c168)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d83018517f14c168)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d83018517f14c168)]
    fn reference_d83018517f14c168(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d83018517f14c168"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de0206fbdf72513c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE0206FBDF72513C,
        GROUP_NAME,
        "count_pcre_influx_de0206fbdf72513c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de0206fbdf72513c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de0206fbdf72513c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de0206fbdf72513c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de0206fbdf72513c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de0206fbdf72513c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de0206fbdf72513c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de0206fbdf72513c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de0206fbdf72513c)]
    #[bench::space_run(args = (8usize), setup = setup_native_de0206fbdf72513c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de0206fbdf72513c)]
    #[bench::alternating(args = (10usize), setup = setup_native_de0206fbdf72513c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de0206fbdf72513c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de0206fbdf72513c)]
    fn native_de0206fbdf72513c(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de0206fbdf72513c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de0206fbdf72513c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE0206FBDF72513C,
        GROUP_NAME,
        "count_rust_influx_de0206fbdf72513c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de0206fbdf72513c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de0206fbdf72513c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de0206fbdf72513c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de0206fbdf72513c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de0206fbdf72513c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de0206fbdf72513c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de0206fbdf72513c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de0206fbdf72513c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de0206fbdf72513c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de0206fbdf72513c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de0206fbdf72513c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de0206fbdf72513c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de0206fbdf72513c)]
    fn rust_de0206fbdf72513c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de0206fbdf72513c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de0206fbdf72513c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE0206FBDF72513C,
        GROUP_NAME,
        "count_rust_influx_de0206fbdf72513c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de0206fbdf72513c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de0206fbdf72513c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de0206fbdf72513c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de0206fbdf72513c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de0206fbdf72513c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de0206fbdf72513c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de0206fbdf72513c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de0206fbdf72513c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de0206fbdf72513c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de0206fbdf72513c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de0206fbdf72513c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de0206fbdf72513c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de0206fbdf72513c)]
    fn reference_de0206fbdf72513c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de0206fbdf72513c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0db4c383f69fdc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0DB4C383F69FDC3,
        GROUP_NAME,
        "count_pcre_p_ref_e0db4c383f69fdc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0db4c383f69fdc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0db4c383f69fdc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0db4c383f69fdc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0db4c383f69fdc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0db4c383f69fdc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0db4c383f69fdc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0db4c383f69fdc3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0db4c383f69fdc3)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0db4c383f69fdc3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0db4c383f69fdc3)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0db4c383f69fdc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0db4c383f69fdc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0db4c383f69fdc3)]
    fn native_e0db4c383f69fdc3(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0db4c383f69fdc3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0db4c383f69fdc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E0DB4C383F69FDC3, GROUP_NAME, "count_rust_p_ref_e0db4c383f69fdc3")]
    #[bench::empty(args = (0usize), setup = setup_rust_e0db4c383f69fdc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0db4c383f69fdc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0db4c383f69fdc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0db4c383f69fdc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0db4c383f69fdc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0db4c383f69fdc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0db4c383f69fdc3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0db4c383f69fdc3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0db4c383f69fdc3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0db4c383f69fdc3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0db4c383f69fdc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0db4c383f69fdc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0db4c383f69fdc3)]
    fn rust_e0db4c383f69fdc3(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0db4c383f69fdc3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0db4c383f69fdc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0DB4C383F69FDC3,
        GROUP_NAME,
        "count_rust_p_ref_e0db4c383f69fdc3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0db4c383f69fdc3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0db4c383f69fdc3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0db4c383f69fdc3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0db4c383f69fdc3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0db4c383f69fdc3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0db4c383f69fdc3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0db4c383f69fdc3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0db4c383f69fdc3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0db4c383f69fdc3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0db4c383f69fdc3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0db4c383f69fdc3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0db4c383f69fdc3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0db4c383f69fdc3)]
    fn reference_e0db4c383f69fdc3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0db4c383f69fdc3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e808d588eb4c899e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E808D588EB4C899E,
        GROUP_NAME,
        "count_pcre_use_parent_e808d588eb4c899e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e808d588eb4c899e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e808d588eb4c899e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e808d588eb4c899e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e808d588eb4c899e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e808d588eb4c899e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e808d588eb4c899e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e808d588eb4c899e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e808d588eb4c899e)]
    #[bench::space_run(args = (8usize), setup = setup_native_e808d588eb4c899e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e808d588eb4c899e)]
    #[bench::alternating(args = (10usize), setup = setup_native_e808d588eb4c899e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e808d588eb4c899e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e808d588eb4c899e)]
    fn native_e808d588eb4c899e(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e808d588eb4c899e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e808d588eb4c899e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E808D588EB4C899E,
        GROUP_NAME,
        "count_rust_use_parent_e808d588eb4c899e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e808d588eb4c899e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e808d588eb4c899e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e808d588eb4c899e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e808d588eb4c899e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e808d588eb4c899e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e808d588eb4c899e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e808d588eb4c899e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e808d588eb4c899e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e808d588eb4c899e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e808d588eb4c899e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e808d588eb4c899e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e808d588eb4c899e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e808d588eb4c899e)]
    fn rust_e808d588eb4c899e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e808d588eb4c899e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e808d588eb4c899e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E808D588EB4C899E,
        GROUP_NAME,
        "count_rust_use_parent_e808d588eb4c899e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e808d588eb4c899e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e808d588eb4c899e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e808d588eb4c899e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e808d588eb4c899e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e808d588eb4c899e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e808d588eb4c899e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e808d588eb4c899e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e808d588eb4c899e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e808d588eb4c899e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e808d588eb4c899e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e808d588eb4c899e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e808d588eb4c899e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e808d588eb4c899e)]
    fn reference_e808d588eb4c899e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e808d588eb4c899e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f96157f8d7e1e691(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F96157F8D7E1E691,
        GROUP_NAME,
        "count_pcre_password_f96157f8d7e1e691"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f96157f8d7e1e691)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f96157f8d7e1e691)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f96157f8d7e1e691)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f96157f8d7e1e691)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f96157f8d7e1e691)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f96157f8d7e1e691)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f96157f8d7e1e691)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f96157f8d7e1e691)]
    #[bench::space_run(args = (8usize), setup = setup_native_f96157f8d7e1e691)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f96157f8d7e1e691)]
    #[bench::alternating(args = (10usize), setup = setup_native_f96157f8d7e1e691)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f96157f8d7e1e691)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f96157f8d7e1e691)]
    fn native_f96157f8d7e1e691(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f96157f8d7e1e691"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f96157f8d7e1e691(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F96157F8D7E1E691,
        GROUP_NAME,
        "count_rust_password_f96157f8d7e1e691"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f96157f8d7e1e691)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f96157f8d7e1e691)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f96157f8d7e1e691)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f96157f8d7e1e691)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f96157f8d7e1e691)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f96157f8d7e1e691)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f96157f8d7e1e691)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f96157f8d7e1e691)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f96157f8d7e1e691)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f96157f8d7e1e691)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f96157f8d7e1e691)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f96157f8d7e1e691)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f96157f8d7e1e691)]
    fn rust_f96157f8d7e1e691(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f96157f8d7e1e691"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f96157f8d7e1e691(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F96157F8D7E1E691,
        GROUP_NAME,
        "count_rust_password_f96157f8d7e1e691"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f96157f8d7e1e691)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f96157f8d7e1e691)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f96157f8d7e1e691)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f96157f8d7e1e691)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f96157f8d7e1e691)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f96157f8d7e1e691)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f96157f8d7e1e691)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f96157f8d7e1e691)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f96157f8d7e1e691)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f96157f8d7e1e691)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f96157f8d7e1e691)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f96157f8d7e1e691)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f96157f8d7e1e691)]
    fn reference_f96157f8d7e1e691(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f96157f8d7e1e691"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a08e1cdea4e4fed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A08E1CDEA4E4FED,
        GROUP_NAME,
        "count_pcre_aposts_count_d_z_0a08e1cdea4e4fed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a08e1cdea4e4fed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a08e1cdea4e4fed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a08e1cdea4e4fed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a08e1cdea4e4fed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a08e1cdea4e4fed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a08e1cdea4e4fed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a08e1cdea4e4fed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a08e1cdea4e4fed)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a08e1cdea4e4fed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a08e1cdea4e4fed)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a08e1cdea4e4fed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a08e1cdea4e4fed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a08e1cdea4e4fed)]
    fn native_0a08e1cdea4e4fed(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a08e1cdea4e4fed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a08e1cdea4e4fed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A08E1CDEA4E4FED,
        GROUP_NAME,
        "count_rust_aposts_count_d_z_0a08e1cdea4e4fed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a08e1cdea4e4fed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a08e1cdea4e4fed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a08e1cdea4e4fed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a08e1cdea4e4fed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a08e1cdea4e4fed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a08e1cdea4e4fed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a08e1cdea4e4fed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a08e1cdea4e4fed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a08e1cdea4e4fed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a08e1cdea4e4fed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a08e1cdea4e4fed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a08e1cdea4e4fed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a08e1cdea4e4fed)]
    fn rust_0a08e1cdea4e4fed(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a08e1cdea4e4fed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a08e1cdea4e4fed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A08E1CDEA4E4FED,
        GROUP_NAME,
        "count_rust_aposts_count_d_z_0a08e1cdea4e4fed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a08e1cdea4e4fed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a08e1cdea4e4fed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a08e1cdea4e4fed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a08e1cdea4e4fed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a08e1cdea4e4fed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a08e1cdea4e4fed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a08e1cdea4e4fed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a08e1cdea4e4fed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a08e1cdea4e4fed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a08e1cdea4e4fed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a08e1cdea4e4fed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a08e1cdea4e4fed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a08e1cdea4e4fed)]
    fn reference_0a08e1cdea4e4fed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a08e1cdea4e4fed"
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
                criterion::BenchmarkId::new(NATIVE_C268D9BEA326E5C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c268d9bea326e5c2(regime);
                    bencher.iter(|| native_c268d9bea326e5c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C268D9BEA326E5C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c268d9bea326e5c2(regime);
                    bencher.iter(|| rust_c268d9bea326e5c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C268D9BEA326E5C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c268d9bea326e5c2(regime);
                    bencher.iter(|| reference_c268d9bea326e5c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C37DC3620F29325A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c37dc3620f29325a(regime);
                    bencher.iter(|| native_c37dc3620f29325a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C37DC3620F29325A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c37dc3620f29325a(regime);
                    bencher.iter(|| rust_c37dc3620f29325a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C37DC3620F29325A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c37dc3620f29325a(regime);
                    bencher.iter(|| reference_c37dc3620f29325a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFDAA36DA25C650F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_afdaa36da25c650f(regime);
                    bencher.iter(|| native_afdaa36da25c650f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFDAA36DA25C650F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afdaa36da25c650f(regime);
                    bencher.iter(|| rust_afdaa36da25c650f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFDAA36DA25C650F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afdaa36da25c650f(regime);
                    bencher.iter(|| reference_afdaa36da25c650f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5A4C2F78B471DE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5a4c2f78b471de1(regime);
                    bencher.iter(|| native_c5a4c2f78b471de1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5A4C2F78B471DE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5a4c2f78b471de1(regime);
                    bencher.iter(|| rust_c5a4c2f78b471de1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5A4C2F78B471DE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5a4c2f78b471de1(regime);
                    bencher.iter(|| reference_c5a4c2f78b471de1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E999DDA9D924C0F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e999dda9d924c0f2(regime);
                    bencher.iter(|| native_e999dda9d924c0f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E999DDA9D924C0F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e999dda9d924c0f2(regime);
                    bencher.iter(|| rust_e999dda9d924c0f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E999DDA9D924C0F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e999dda9d924c0f2(regime);
                    bencher.iter(|| reference_e999dda9d924c0f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDF1308AC8BA8363.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_edf1308ac8ba8363(regime);
                    bencher.iter(|| rust_edf1308ac8ba8363(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDF1308AC8BA8363.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_edf1308ac8ba8363(regime);
                    bencher.iter(|| reference_edf1308ac8ba8363(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_495703815AD40B77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_495703815ad40b77(regime);
                    bencher.iter(|| native_495703815ad40b77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_495703815AD40B77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_495703815ad40b77(regime);
                    bencher.iter(|| rust_495703815ad40b77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_495703815AD40B77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_495703815ad40b77(regime);
                    bencher.iter(|| reference_495703815ad40b77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C3A2CE18CF99A8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c3a2ce18cf99a8c(regime);
                    bencher.iter(|| native_7c3a2ce18cf99a8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C3A2CE18CF99A8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c3a2ce18cf99a8c(regime);
                    bencher.iter(|| rust_7c3a2ce18cf99a8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C3A2CE18CF99A8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c3a2ce18cf99a8c(regime);
                    bencher.iter(|| reference_7c3a2ce18cf99a8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C8F910F11F2DFA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c8f910f11f2dfa2(regime);
                    bencher.iter(|| rust_6c8f910f11f2dfa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C8F910F11F2DFA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c8f910f11f2dfa2(regime);
                    bencher.iter(|| reference_6c8f910f11f2dfa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A66A69EB53095E05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a66a69eb53095e05(regime);
                    bencher.iter(|| rust_a66a69eb53095e05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A66A69EB53095E05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a66a69eb53095e05(regime);
                    bencher.iter(|| reference_a66a69eb53095e05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6141CB0BD569A65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6141cb0bd569a65(regime);
                    bencher.iter(|| native_b6141cb0bd569a65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6141CB0BD569A65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6141cb0bd569a65(regime);
                    bencher.iter(|| rust_b6141cb0bd569a65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6141CB0BD569A65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6141cb0bd569a65(regime);
                    bencher.iter(|| reference_b6141cb0bd569a65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64CE74020044C9A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64ce74020044c9a2(regime);
                    bencher.iter(|| native_64ce74020044c9a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64CE74020044C9A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64ce74020044c9a2(regime);
                    bencher.iter(|| rust_64ce74020044c9a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64CE74020044C9A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64ce74020044c9a2(regime);
                    bencher.iter(|| reference_64ce74020044c9a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9736401B10F78BF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9736401b10f78bf3(regime);
                    bencher.iter(|| native_9736401b10f78bf3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9736401B10F78BF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9736401b10f78bf3(regime);
                    bencher.iter(|| rust_9736401b10f78bf3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9736401B10F78BF3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9736401b10f78bf3(regime);
                    bencher.iter(|| reference_9736401b10f78bf3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D15DA59708D5647F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d15da59708d5647f(regime);
                    bencher.iter(|| native_d15da59708d5647f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D15DA59708D5647F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d15da59708d5647f(regime);
                    bencher.iter(|| rust_d15da59708d5647f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D15DA59708D5647F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d15da59708d5647f(regime);
                    bencher.iter(|| reference_d15da59708d5647f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F074D5502AE8C40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f074d5502ae8c40(regime);
                    bencher.iter(|| native_7f074d5502ae8c40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F074D5502AE8C40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f074d5502ae8c40(regime);
                    bencher.iter(|| rust_7f074d5502ae8c40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F074D5502AE8C40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f074d5502ae8c40(regime);
                    bencher.iter(|| reference_7f074d5502ae8c40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46FA3409D9176391.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46fa3409d9176391(regime);
                    bencher.iter(|| native_46fa3409d9176391(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46FA3409D9176391.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46fa3409d9176391(regime);
                    bencher.iter(|| rust_46fa3409d9176391(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46FA3409D9176391.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46fa3409d9176391(regime);
                    bencher.iter(|| reference_46fa3409d9176391(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EE9D769BE4052B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ee9d769be4052b9(regime);
                    bencher.iter(|| native_0ee9d769be4052b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EE9D769BE4052B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ee9d769be4052b9(regime);
                    bencher.iter(|| rust_0ee9d769be4052b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EE9D769BE4052B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ee9d769be4052b9(regime);
                    bencher.iter(|| reference_0ee9d769be4052b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F6C9E80F65C4D96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f6c9e80f65c4d96(regime);
                    bencher.iter(|| native_5f6c9e80f65c4d96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F6C9E80F65C4D96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f6c9e80f65c4d96(regime);
                    bencher.iter(|| rust_5f6c9e80f65c4d96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F6C9E80F65C4D96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f6c9e80f65c4d96(regime);
                    bencher.iter(|| reference_5f6c9e80f65c4d96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72812310E14F7406.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72812310e14f7406(regime);
                    bencher.iter(|| native_72812310e14f7406(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72812310E14F7406.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72812310e14f7406(regime);
                    bencher.iter(|| rust_72812310e14f7406(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72812310E14F7406.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72812310e14f7406(regime);
                    bencher.iter(|| reference_72812310e14f7406(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_86F55810127DAE3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86f55810127dae3f(regime);
                    bencher.iter(|| native_86f55810127dae3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86F55810127DAE3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86f55810127dae3f(regime);
                    bencher.iter(|| rust_86f55810127dae3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86F55810127DAE3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86f55810127dae3f(regime);
                    bencher.iter(|| reference_86f55810127dae3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_886FC55E3B39B131.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_886fc55e3b39b131(regime);
                    bencher.iter(|| native_886fc55e3b39b131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_886FC55E3B39B131.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_886fc55e3b39b131(regime);
                    bencher.iter(|| rust_886fc55e3b39b131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_886FC55E3B39B131.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_886fc55e3b39b131(regime);
                    bencher.iter(|| reference_886fc55e3b39b131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B4FD94B08F30C8CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b4fd94b08f30c8cb(regime);
                    bencher.iter(|| native_b4fd94b08f30c8cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4FD94B08F30C8CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4fd94b08f30c8cb(regime);
                    bencher.iter(|| rust_b4fd94b08f30c8cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4FD94B08F30C8CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4fd94b08f30c8cb(regime);
                    bencher.iter(|| reference_b4fd94b08f30c8cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5F9023C7BD9002B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5f9023c7bd9002b(regime);
                    bencher.iter(|| native_b5f9023c7bd9002b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5F9023C7BD9002B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5f9023c7bd9002b(regime);
                    bencher.iter(|| rust_b5f9023c7bd9002b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5F9023C7BD9002B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5f9023c7bd9002b(regime);
                    bencher.iter(|| reference_b5f9023c7bd9002b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA213B3777AC9396.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba213b3777ac9396(regime);
                    bencher.iter(|| native_ba213b3777ac9396(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA213B3777AC9396.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba213b3777ac9396(regime);
                    bencher.iter(|| rust_ba213b3777ac9396(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA213B3777AC9396.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba213b3777ac9396(regime);
                    bencher.iter(|| reference_ba213b3777ac9396(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF8452F9BD6EB434.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf8452f9bd6eb434(regime);
                    bencher.iter(|| native_bf8452f9bd6eb434(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF8452F9BD6EB434.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf8452f9bd6eb434(regime);
                    bencher.iter(|| rust_bf8452f9bd6eb434(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF8452F9BD6EB434.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf8452f9bd6eb434(regime);
                    bencher.iter(|| reference_bf8452f9bd6eb434(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D1CD609A7C6C5425.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d1cd609a7c6c5425(regime);
                    bencher.iter(|| native_d1cd609a7c6c5425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1CD609A7C6C5425.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1cd609a7c6c5425(regime);
                    bencher.iter(|| rust_d1cd609a7c6c5425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1CD609A7C6C5425.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1cd609a7c6c5425(regime);
                    bencher.iter(|| reference_d1cd609a7c6c5425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D83018517F14C168.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d83018517f14c168(regime);
                    bencher.iter(|| native_d83018517f14c168(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D83018517F14C168.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d83018517f14c168(regime);
                    bencher.iter(|| rust_d83018517f14c168(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D83018517F14C168.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d83018517f14c168(regime);
                    bencher.iter(|| reference_d83018517f14c168(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE0206FBDF72513C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de0206fbdf72513c(regime);
                    bencher.iter(|| native_de0206fbdf72513c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE0206FBDF72513C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de0206fbdf72513c(regime);
                    bencher.iter(|| rust_de0206fbdf72513c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE0206FBDF72513C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de0206fbdf72513c(regime);
                    bencher.iter(|| reference_de0206fbdf72513c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0DB4C383F69FDC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0db4c383f69fdc3(regime);
                    bencher.iter(|| native_e0db4c383f69fdc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0DB4C383F69FDC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0db4c383f69fdc3(regime);
                    bencher.iter(|| rust_e0db4c383f69fdc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0DB4C383F69FDC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0db4c383f69fdc3(regime);
                    bencher.iter(|| reference_e0db4c383f69fdc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E808D588EB4C899E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e808d588eb4c899e(regime);
                    bencher.iter(|| native_e808d588eb4c899e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E808D588EB4C899E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e808d588eb4c899e(regime);
                    bencher.iter(|| rust_e808d588eb4c899e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E808D588EB4C899E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e808d588eb4c899e(regime);
                    bencher.iter(|| reference_e808d588eb4c899e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F96157F8D7E1E691.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f96157f8d7e1e691(regime);
                    bencher.iter(|| native_f96157f8d7e1e691(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F96157F8D7E1E691.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f96157f8d7e1e691(regime);
                    bencher.iter(|| rust_f96157f8d7e1e691(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F96157F8D7E1E691.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f96157f8d7e1e691(regime);
                    bencher.iter(|| reference_f96157f8d7e1e691(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A08E1CDEA4E4FED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a08e1cdea4e4fed(regime);
                    bencher.iter(|| native_0a08e1cdea4e4fed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A08E1CDEA4E4FED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a08e1cdea4e4fed(regime);
                    bencher.iter(|| rust_0a08e1cdea4e4fed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A08E1CDEA4E4FED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a08e1cdea4e4fed(regime);
                    bencher.iter(|| reference_0a08e1cdea4e4fed(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_C268D9BEA326E5C2 , RUST_C268D9BEA326E5C2 , REFERENCE_C268D9BEA326E5C2 , NATIVE_C37DC3620F29325A , RUST_C37DC3620F29325A , REFERENCE_C37DC3620F29325A , NATIVE_AFDAA36DA25C650F , RUST_AFDAA36DA25C650F , REFERENCE_AFDAA36DA25C650F , NATIVE_C5A4C2F78B471DE1 , RUST_C5A4C2F78B471DE1 , REFERENCE_C5A4C2F78B471DE1 , NATIVE_E999DDA9D924C0F2 , RUST_E999DDA9D924C0F2 , REFERENCE_E999DDA9D924C0F2 , RUST_EDF1308AC8BA8363 , REFERENCE_EDF1308AC8BA8363 , NATIVE_495703815AD40B77 , RUST_495703815AD40B77 , REFERENCE_495703815AD40B77 , NATIVE_7C3A2CE18CF99A8C , RUST_7C3A2CE18CF99A8C , REFERENCE_7C3A2CE18CF99A8C , RUST_6C8F910F11F2DFA2 , REFERENCE_6C8F910F11F2DFA2 , RUST_A66A69EB53095E05 , REFERENCE_A66A69EB53095E05 , NATIVE_B6141CB0BD569A65 , RUST_B6141CB0BD569A65 , REFERENCE_B6141CB0BD569A65 , NATIVE_64CE74020044C9A2 , RUST_64CE74020044C9A2 , REFERENCE_64CE74020044C9A2 , NATIVE_9736401B10F78BF3 , RUST_9736401B10F78BF3 , REFERENCE_9736401B10F78BF3 , NATIVE_D15DA59708D5647F , RUST_D15DA59708D5647F , REFERENCE_D15DA59708D5647F , NATIVE_7F074D5502AE8C40 , RUST_7F074D5502AE8C40 , REFERENCE_7F074D5502AE8C40 , NATIVE_46FA3409D9176391 , RUST_46FA3409D9176391 , REFERENCE_46FA3409D9176391 , NATIVE_0EE9D769BE4052B9 , RUST_0EE9D769BE4052B9 , REFERENCE_0EE9D769BE4052B9 , NATIVE_5F6C9E80F65C4D96 , RUST_5F6C9E80F65C4D96 , REFERENCE_5F6C9E80F65C4D96 , NATIVE_72812310E14F7406 , RUST_72812310E14F7406 , REFERENCE_72812310E14F7406 , NATIVE_86F55810127DAE3F , RUST_86F55810127DAE3F , REFERENCE_86F55810127DAE3F , NATIVE_886FC55E3B39B131 , RUST_886FC55E3B39B131 , REFERENCE_886FC55E3B39B131 , NATIVE_B4FD94B08F30C8CB , RUST_B4FD94B08F30C8CB , REFERENCE_B4FD94B08F30C8CB , NATIVE_B5F9023C7BD9002B , RUST_B5F9023C7BD9002B , REFERENCE_B5F9023C7BD9002B , NATIVE_BA213B3777AC9396 , RUST_BA213B3777AC9396 , REFERENCE_BA213B3777AC9396 , NATIVE_BF8452F9BD6EB434 , RUST_BF8452F9BD6EB434 , REFERENCE_BF8452F9BD6EB434 , NATIVE_D1CD609A7C6C5425 , RUST_D1CD609A7C6C5425 , REFERENCE_D1CD609A7C6C5425 , NATIVE_D83018517F14C168 , RUST_D83018517F14C168 , REFERENCE_D83018517F14C168 , NATIVE_DE0206FBDF72513C , RUST_DE0206FBDF72513C , REFERENCE_DE0206FBDF72513C , NATIVE_E0DB4C383F69FDC3 , RUST_E0DB4C383F69FDC3 , REFERENCE_E0DB4C383F69FDC3 , NATIVE_E808D588EB4C899E , RUST_E808D588EB4C899E , REFERENCE_E808D588EB4C899E , NATIVE_F96157F8D7E1E691 , RUST_F96157F8D7E1E691 , REFERENCE_F96157F8D7E1E691 , NATIVE_0A08E1CDEA4E4FED , RUST_0A08E1CDEA4E4FED , REFERENCE_0A08E1CDEA4E4FED] , } , } ,);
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
