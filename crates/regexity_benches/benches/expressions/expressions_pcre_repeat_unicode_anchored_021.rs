//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_021";
regexity::regex!(Native0, "^<\\?php\\s+\\?>\\r?\\n?", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^<\\?php\\s+\\?>\\r?\\n?", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^Version +: (.+)$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^Version +: (.+)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\ACVE-\\d{4}-\\d{4,}\\z", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\ACVE-\\d{4}-\\d{4,}\\z", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\AOSV-\\d{4}-\\d+\\z", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\AOSV-\\d{4}-\\d+\\z", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^127\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}$",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^127\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^#--.*?^#\\+\\+", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^#--.*?^#\\+\\+", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^=pod.*?=cut", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^=pod.*?=cut", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^http://[A-Za-z0-9\\-.]*\\.googlecode\\.com/files.*",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^http://[A-Za-z0-9\\-.]*\\.googlecode\\.com/files.*",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^Subject:\\s*(.*\\S)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^Subject:\\s*(.*\\S)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^<svg[^>]*(class=\\\"([^\"]*)\\\")[^>]*>",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^<svg[^>]*(class=\\\"([^\"]*)\\\")[^>]*>",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^# Date:\\s*(\\S+)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^# Date:\\s*(\\S+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^# BuildTime:\\s*(\\S+)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^# BuildTime:\\s*(\\S+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^>FGENESH:\\[mRNA\\]\\s*(\\d+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^>FGENESH:\\[mRNA\\]\\s*(\\d+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\ASHA-256 hash:\\s*(\\S+)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\ASHA-256 hash:\\s*(\\S+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^# SVN revision:\\s*(\\S+)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^# SVN revision:\\s*(\\S+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^Content-Length:\\s*(\\d+)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^Content-Length:\\s*(\\d+)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^Location:\\s*(.+)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^Location:\\s*(.+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^<\\s*([^\\s>!]+).*?>$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^<\\s*([^\\s>!]+).*?>$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^>\\s*(\\S+)\\s*", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^>\\s*(\\S+)\\s*", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^;\\s*([\\w\\s#]+)\\s*;$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^;\\s*([\\w\\s#]+)\\s*;$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^include::\\s*", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^include::\\s*", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^10\\.13[.\\d]*", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^10\\.13[.\\d]*", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^UPGRADING.*", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^UPGRADING.*", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^CREATE OR REPLACE.*", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^CREATE OR REPLACE.*", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^10\\.12[.\\d]*", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^10\\.12[.\\d]*", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^10\\.14[.\\d]*", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^10\\.14[.\\d]*", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^Valid-requests\\s*", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^Valid-requests\\s*", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\ACartfile[^/]*\\z", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\ACartfile[^/]*\\z", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^https:\\/\\/[^\\n\\r]*$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^https:\\/\\/[^\\n\\r]*$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^VERSION:2\\.1\\s*$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^VERSION:2\\.1\\s*$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\Acontributing[^/]*\\z", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\Acontributing[^/]*\\z", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^Glimmer\\S*\\s+\\(Version\\s*\\S+\\)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^Glimmer\\S*\\s+\\(Version\\s*\\S+\\)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10586usize,
        id: "186908ad877d1273",
        pattern: "^<\\?php\\s+\\?>\\r?\\n?",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/lib/PhpParser/PrettyPrinterAbstract.php",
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
        index: 10896usize,
        id: "ed6848c73f5d5ed2",
        pattern: "^Version +: (.+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/provider/package/freebsd/pkgng.rb",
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
        index: 7076usize,
        id: "aecfd155b8da0566",
        pattern: "\\ACVE-\\d{4}-\\d{4,}\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/patches.rb",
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
        index: 7087usize,
        id: "bf4a87f664f675cf",
        pattern: "\\AOSV-\\d{4}-\\d+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/patches.rb",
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
        index: 10516usize,
        id: "d3ab642eb809d479",
        pattern: "^127\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}$",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/http/request.rb",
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
        index: 8682usize,
        id: "4bcdf4d1f6e8cfb2",
        pattern: "^#--.*?^#\\+\\+",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/rdoc/parser/puppet_parser_core.rb",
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
        index: 10615usize,
        id: "4998094f386dd409",
        pattern: "^=pod.*?=cut",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/check_sql_linter.pl",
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
        index: 12580usize,
        id: "f5874cb49eff2cb5",
        pattern: "^http://[A-Za-z0-9\\-.]*\\.googlecode\\.com/files.*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 10856usize,
        id: "11f5a6c8d2aaf10c",
        pattern: "^Subject:\\s*(.*\\S)",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/EmailParser.pm",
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
        index: 10605usize,
        id: "db2fb5a8b4d10ef6",
        pattern: "^<svg[^>]*(class=\\\"([^\"]*)\\\")[^>]*>",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Twig/Extension/GravExtension.php",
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
        index: 8643usize,
        id: "04780ac2b281e526",
        pattern: "^# Date:\\s*(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/rule-qa/import-logs",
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
        index: 8641usize,
        id: "08183bd93e979db1",
        pattern: "^# BuildTime:\\s*(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/rule-qa/corpus-hourly",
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
        index: 10623usize,
        id: "0e2ee39c1f7b97dc",
        pattern: "^>FGENESH:\\[mRNA\\]\\s*(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Fgenesh.pm",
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
        index: 7089usize,
        id: "156fc49437e672f4",
        pattern: "\\ASHA-256 hash:\\s*(\\S+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/install_steps.rb",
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
        index: 8647usize,
        id: "3f8f889180c7b114",
        pattern: "^# SVN revision:\\s*(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/rule-qa/import-logs",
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
        index: 10695usize,
        id: "4a9655a7950546c2",
        pattern: "^Content-Length:\\s*(\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Http.php",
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
        index: 10795usize,
        id: "b1340185ddfeee13",
        pattern: "^Location:\\s*(.+)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Http.php",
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
        index: 10592usize,
        id: "1f75ede3ebc7dd8f",
        pattern: "^<\\s*([^\\s>!]+).*?>$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Helpers/Truncator.php",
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
        index: 10626usize,
        id: "7b4c1c67a0933558",
        pattern: "^>\\s*(\\S+)\\s*",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/fasta.pm",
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
        index: 10551usize,
        id: "2966f2b3b544de14",
        pattern: "^;\\s*([\\w\\s#]+)\\s*;$",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/TerosTechnology/vscode-terosHDL/blob/504877a59819644f9c7ae204fbe88cc5854951e5/syntaxes/log.tmLanguage.json",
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
        index: 12679usize,
        id: "37ea5de2a2b284d0",
        pattern: "^include::\\s*",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/Documentation/build-docdep.perl",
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
        index: 10514usize,
        id: "56d8eb5141d71a24",
        pattern: "^10\\.13[.\\d]*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/formula-analytics.rb",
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
        index: 10872usize,
        id: "7000230b7a61ae94",
        pattern: "^UPGRADING.*",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Pod/HTML.pm",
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
        index: 10688usize,
        id: "70161d9e53bca37a",
        pattern: "^CREATE OR REPLACE.*",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/DB/Oracle.pm",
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
        index: 10513usize,
        id: "7162fc55c5c39963",
        pattern: "^10\\.12[.\\d]*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/formula-analytics.rb",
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
        index: 10515usize,
        id: "a1e9eafe8442eff5",
        pattern: "^10\\.14[.\\d]*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/formula-analytics.rb",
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
        index: 10894usize,
        id: "ca6d2b16b914b727",
        pattern: "^Valid-requests\\s*",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsimport.perl",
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
        index: 7077usize,
        id: "2f0a81bcc3aa1c79",
        pattern: "\\ACartfile[^/]*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/file_detector.rb",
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
        index: 12617usize,
        id: "57550949d7693b36",
        pattern: "^https:\\/\\/[^\\n\\r]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/UrlRedirector.php",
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
        index: 10890usize,
        id: "62cf867b96ad5973",
        pattern: "^VERSION:2\\.1\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_vcard.php",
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
        index: 7209usize,
        id: "9227449ae5003d7d",
        pattern: "\\Acontributing[^/]*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/file_detector.rb",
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
        index: 10724usize,
        id: "17b2e14504374e35",
        pattern: "^Glimmer\\S*\\s+\\(Version\\s*\\S+\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Glimmer.pm",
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
    fn setup_rust_186908ad877d1273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_186908AD877D1273,
        GROUP_NAME,
        "count_rust_php_s_r_n_186908ad877d1273"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_186908ad877d1273)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_186908ad877d1273)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_186908ad877d1273)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_186908ad877d1273)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_186908ad877d1273)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_186908ad877d1273)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_186908ad877d1273)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_186908ad877d1273)]
    #[bench::space_run(args = (8usize), setup = setup_rust_186908ad877d1273)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_186908ad877d1273)]
    #[bench::alternating(args = (10usize), setup = setup_rust_186908ad877d1273)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_186908ad877d1273)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_186908ad877d1273)]
    fn rust_186908ad877d1273(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_186908ad877d1273"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_186908ad877d1273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_186908AD877D1273,
        GROUP_NAME,
        "count_rust_php_s_r_n_186908ad877d1273"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_186908ad877d1273)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_186908ad877d1273)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_186908ad877d1273)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_186908ad877d1273)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_186908ad877d1273)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_186908ad877d1273)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_186908ad877d1273)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_186908ad877d1273)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_186908ad877d1273)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_186908ad877d1273)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_186908ad877d1273)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_186908ad877d1273)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_186908ad877d1273)]
    fn reference_186908ad877d1273(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_186908ad877d1273"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed6848c73f5d5ed2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ED6848C73F5D5ED2,
        GROUP_NAME,
        "count_pcre_version_ed6848c73f5d5ed2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ed6848c73f5d5ed2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed6848c73f5d5ed2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed6848c73f5d5ed2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed6848c73f5d5ed2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed6848c73f5d5ed2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed6848c73f5d5ed2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed6848c73f5d5ed2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed6848c73f5d5ed2)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed6848c73f5d5ed2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed6848c73f5d5ed2)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed6848c73f5d5ed2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed6848c73f5d5ed2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed6848c73f5d5ed2)]
    fn native_ed6848c73f5d5ed2(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed6848c73f5d5ed2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed6848c73f5d5ed2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED6848C73F5D5ED2,
        GROUP_NAME,
        "count_rust_version_ed6848c73f5d5ed2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed6848c73f5d5ed2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed6848c73f5d5ed2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed6848c73f5d5ed2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed6848c73f5d5ed2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed6848c73f5d5ed2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed6848c73f5d5ed2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed6848c73f5d5ed2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed6848c73f5d5ed2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed6848c73f5d5ed2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed6848c73f5d5ed2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed6848c73f5d5ed2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed6848c73f5d5ed2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed6848c73f5d5ed2)]
    fn rust_ed6848c73f5d5ed2(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed6848c73f5d5ed2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed6848c73f5d5ed2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED6848C73F5D5ED2,
        GROUP_NAME,
        "count_rust_version_ed6848c73f5d5ed2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed6848c73f5d5ed2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed6848c73f5d5ed2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed6848c73f5d5ed2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed6848c73f5d5ed2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed6848c73f5d5ed2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed6848c73f5d5ed2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed6848c73f5d5ed2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed6848c73f5d5ed2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed6848c73f5d5ed2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed6848c73f5d5ed2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed6848c73f5d5ed2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed6848c73f5d5ed2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed6848c73f5d5ed2)]
    fn reference_ed6848c73f5d5ed2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed6848c73f5d5ed2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aecfd155b8da0566(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AECFD155B8DA0566,
        GROUP_NAME,
        "count_rust_acve_d_4_d_aecfd155b8da0566"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aecfd155b8da0566)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aecfd155b8da0566)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aecfd155b8da0566)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aecfd155b8da0566)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aecfd155b8da0566)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aecfd155b8da0566)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aecfd155b8da0566)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aecfd155b8da0566)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aecfd155b8da0566)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aecfd155b8da0566)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aecfd155b8da0566)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aecfd155b8da0566)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aecfd155b8da0566)]
    fn rust_aecfd155b8da0566(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aecfd155b8da0566"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aecfd155b8da0566(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AECFD155B8DA0566,
        GROUP_NAME,
        "count_rust_acve_d_4_d_aecfd155b8da0566"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aecfd155b8da0566)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aecfd155b8da0566)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aecfd155b8da0566)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aecfd155b8da0566)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aecfd155b8da0566)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aecfd155b8da0566)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aecfd155b8da0566)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aecfd155b8da0566)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aecfd155b8da0566)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aecfd155b8da0566)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aecfd155b8da0566)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aecfd155b8da0566)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aecfd155b8da0566)]
    fn reference_aecfd155b8da0566(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aecfd155b8da0566"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf4a87f664f675cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF4A87F664F675CF,
        GROUP_NAME,
        "count_rust_aosv_d_4_d_bf4a87f664f675cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf4a87f664f675cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf4a87f664f675cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf4a87f664f675cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf4a87f664f675cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf4a87f664f675cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf4a87f664f675cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf4a87f664f675cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf4a87f664f675cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf4a87f664f675cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf4a87f664f675cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf4a87f664f675cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf4a87f664f675cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf4a87f664f675cf)]
    fn rust_bf4a87f664f675cf(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf4a87f664f675cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf4a87f664f675cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF4A87F664F675CF,
        GROUP_NAME,
        "count_rust_aosv_d_4_d_bf4a87f664f675cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf4a87f664f675cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf4a87f664f675cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf4a87f664f675cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf4a87f664f675cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf4a87f664f675cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf4a87f664f675cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf4a87f664f675cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf4a87f664f675cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf4a87f664f675cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf4a87f664f675cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf4a87f664f675cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf4a87f664f675cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf4a87f664f675cf)]
    fn reference_bf4a87f664f675cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf4a87f664f675cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3ab642eb809d479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D3AB642EB809D479,
        GROUP_NAME,
        "count_pcre_127_d_1_3_d3ab642eb809d479"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d3ab642eb809d479)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3ab642eb809d479)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3ab642eb809d479)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3ab642eb809d479)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3ab642eb809d479)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3ab642eb809d479)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3ab642eb809d479)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3ab642eb809d479)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3ab642eb809d479)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3ab642eb809d479)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3ab642eb809d479)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3ab642eb809d479)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3ab642eb809d479)]
    fn native_d3ab642eb809d479(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3ab642eb809d479"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3ab642eb809d479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3AB642EB809D479,
        GROUP_NAME,
        "count_rust_127_d_1_3_d3ab642eb809d479"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3ab642eb809d479)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3ab642eb809d479)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3ab642eb809d479)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3ab642eb809d479)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3ab642eb809d479)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3ab642eb809d479)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3ab642eb809d479)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3ab642eb809d479)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3ab642eb809d479)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3ab642eb809d479)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3ab642eb809d479)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3ab642eb809d479)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3ab642eb809d479)]
    fn rust_d3ab642eb809d479(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3ab642eb809d479"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3ab642eb809d479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3AB642EB809D479,
        GROUP_NAME,
        "count_rust_127_d_1_3_d3ab642eb809d479"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3ab642eb809d479)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3ab642eb809d479)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3ab642eb809d479)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3ab642eb809d479)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3ab642eb809d479)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3ab642eb809d479)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3ab642eb809d479)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3ab642eb809d479)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3ab642eb809d479)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3ab642eb809d479)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3ab642eb809d479)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3ab642eb809d479)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3ab642eb809d479)]
    fn reference_d3ab642eb809d479(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3ab642eb809d479"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bcdf4d1f6e8cfb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BCDF4D1F6E8CFB2,
        GROUP_NAME,
        "count_rust_pattern_4bcdf4d1f6e8cfb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bcdf4d1f6e8cfb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bcdf4d1f6e8cfb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bcdf4d1f6e8cfb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bcdf4d1f6e8cfb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bcdf4d1f6e8cfb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bcdf4d1f6e8cfb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bcdf4d1f6e8cfb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bcdf4d1f6e8cfb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bcdf4d1f6e8cfb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bcdf4d1f6e8cfb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bcdf4d1f6e8cfb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bcdf4d1f6e8cfb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bcdf4d1f6e8cfb2)]
    fn rust_4bcdf4d1f6e8cfb2(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bcdf4d1f6e8cfb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bcdf4d1f6e8cfb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BCDF4D1F6E8CFB2,
        GROUP_NAME,
        "count_rust_pattern_4bcdf4d1f6e8cfb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bcdf4d1f6e8cfb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bcdf4d1f6e8cfb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bcdf4d1f6e8cfb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bcdf4d1f6e8cfb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bcdf4d1f6e8cfb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bcdf4d1f6e8cfb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bcdf4d1f6e8cfb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bcdf4d1f6e8cfb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bcdf4d1f6e8cfb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bcdf4d1f6e8cfb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bcdf4d1f6e8cfb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bcdf4d1f6e8cfb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bcdf4d1f6e8cfb2)]
    fn reference_4bcdf4d1f6e8cfb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bcdf4d1f6e8cfb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4998094f386dd409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4998094F386DD409,
        GROUP_NAME,
        "count_rust_pod_cut_4998094f386dd409"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4998094f386dd409)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4998094f386dd409)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4998094f386dd409)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4998094f386dd409)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4998094f386dd409)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4998094f386dd409)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4998094f386dd409)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4998094f386dd409)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4998094f386dd409)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4998094f386dd409)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4998094f386dd409)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4998094f386dd409)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4998094f386dd409)]
    fn rust_4998094f386dd409(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4998094f386dd409"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4998094f386dd409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4998094F386DD409,
        GROUP_NAME,
        "count_rust_pod_cut_4998094f386dd409"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4998094f386dd409)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4998094f386dd409)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4998094f386dd409)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4998094f386dd409)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4998094f386dd409)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4998094f386dd409)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4998094f386dd409)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4998094f386dd409)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4998094f386dd409)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4998094f386dd409)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4998094f386dd409)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4998094f386dd409)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4998094f386dd409)]
    fn reference_4998094f386dd409(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4998094f386dd409"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5874cb49eff2cb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5874CB49EFF2CB5,
        GROUP_NAME,
        "count_rust_http_a_za_z0_f5874cb49eff2cb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5874cb49eff2cb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5874cb49eff2cb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5874cb49eff2cb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5874cb49eff2cb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5874cb49eff2cb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5874cb49eff2cb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5874cb49eff2cb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5874cb49eff2cb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5874cb49eff2cb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5874cb49eff2cb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5874cb49eff2cb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5874cb49eff2cb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5874cb49eff2cb5)]
    fn rust_f5874cb49eff2cb5(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5874cb49eff2cb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5874cb49eff2cb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5874CB49EFF2CB5,
        GROUP_NAME,
        "count_rust_http_a_za_z0_f5874cb49eff2cb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5874cb49eff2cb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5874cb49eff2cb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5874cb49eff2cb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5874cb49eff2cb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5874cb49eff2cb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5874cb49eff2cb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5874cb49eff2cb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5874cb49eff2cb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5874cb49eff2cb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5874cb49eff2cb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5874cb49eff2cb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5874cb49eff2cb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5874cb49eff2cb5)]
    fn reference_f5874cb49eff2cb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5874cb49eff2cb5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11f5a6c8d2aaf10c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11F5A6C8D2AAF10C,
        GROUP_NAME,
        "count_pcre_subject_s_s_11f5a6c8d2aaf10c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11f5a6c8d2aaf10c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11f5a6c8d2aaf10c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11f5a6c8d2aaf10c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11f5a6c8d2aaf10c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11f5a6c8d2aaf10c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11f5a6c8d2aaf10c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11f5a6c8d2aaf10c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11f5a6c8d2aaf10c)]
    #[bench::space_run(args = (8usize), setup = setup_native_11f5a6c8d2aaf10c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11f5a6c8d2aaf10c)]
    #[bench::alternating(args = (10usize), setup = setup_native_11f5a6c8d2aaf10c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11f5a6c8d2aaf10c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11f5a6c8d2aaf10c)]
    fn native_11f5a6c8d2aaf10c(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11f5a6c8d2aaf10c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11f5a6c8d2aaf10c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11F5A6C8D2AAF10C,
        GROUP_NAME,
        "count_rust_subject_s_s_11f5a6c8d2aaf10c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11f5a6c8d2aaf10c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11f5a6c8d2aaf10c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11f5a6c8d2aaf10c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11f5a6c8d2aaf10c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11f5a6c8d2aaf10c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11f5a6c8d2aaf10c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11f5a6c8d2aaf10c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11f5a6c8d2aaf10c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11f5a6c8d2aaf10c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11f5a6c8d2aaf10c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11f5a6c8d2aaf10c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11f5a6c8d2aaf10c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11f5a6c8d2aaf10c)]
    fn rust_11f5a6c8d2aaf10c(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11f5a6c8d2aaf10c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11f5a6c8d2aaf10c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11F5A6C8D2AAF10C,
        GROUP_NAME,
        "count_rust_subject_s_s_11f5a6c8d2aaf10c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11f5a6c8d2aaf10c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11f5a6c8d2aaf10c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11f5a6c8d2aaf10c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11f5a6c8d2aaf10c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11f5a6c8d2aaf10c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11f5a6c8d2aaf10c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11f5a6c8d2aaf10c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11f5a6c8d2aaf10c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11f5a6c8d2aaf10c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11f5a6c8d2aaf10c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11f5a6c8d2aaf10c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11f5a6c8d2aaf10c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11f5a6c8d2aaf10c)]
    fn reference_11f5a6c8d2aaf10c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11f5a6c8d2aaf10c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db2fb5a8b4d10ef6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB2FB5A8B4D10EF6,
        GROUP_NAME,
        "count_rust_svg_class_db2fb5a8b4d10ef6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db2fb5a8b4d10ef6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db2fb5a8b4d10ef6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db2fb5a8b4d10ef6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db2fb5a8b4d10ef6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db2fb5a8b4d10ef6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db2fb5a8b4d10ef6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db2fb5a8b4d10ef6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db2fb5a8b4d10ef6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db2fb5a8b4d10ef6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db2fb5a8b4d10ef6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db2fb5a8b4d10ef6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db2fb5a8b4d10ef6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db2fb5a8b4d10ef6)]
    fn rust_db2fb5a8b4d10ef6(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db2fb5a8b4d10ef6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db2fb5a8b4d10ef6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB2FB5A8B4D10EF6,
        GROUP_NAME,
        "count_rust_svg_class_db2fb5a8b4d10ef6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db2fb5a8b4d10ef6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db2fb5a8b4d10ef6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db2fb5a8b4d10ef6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db2fb5a8b4d10ef6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db2fb5a8b4d10ef6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db2fb5a8b4d10ef6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db2fb5a8b4d10ef6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db2fb5a8b4d10ef6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db2fb5a8b4d10ef6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db2fb5a8b4d10ef6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db2fb5a8b4d10ef6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db2fb5a8b4d10ef6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db2fb5a8b4d10ef6)]
    fn reference_db2fb5a8b4d10ef6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db2fb5a8b4d10ef6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_04780ac2b281e526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_04780AC2B281E526,
        GROUP_NAME,
        "count_pcre_date_s_s_04780ac2b281e526"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_04780ac2b281e526)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_04780ac2b281e526)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_04780ac2b281e526)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_04780ac2b281e526)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_04780ac2b281e526)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_04780ac2b281e526)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_04780ac2b281e526)]
    #[bench::zero_run(args = (7usize), setup = setup_native_04780ac2b281e526)]
    #[bench::space_run(args = (8usize), setup = setup_native_04780ac2b281e526)]
    #[bench::newline_run(args = (9usize), setup = setup_native_04780ac2b281e526)]
    #[bench::alternating(args = (10usize), setup = setup_native_04780ac2b281e526)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_04780ac2b281e526)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_04780ac2b281e526)]
    fn native_04780ac2b281e526(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_04780ac2b281e526"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04780ac2b281e526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04780AC2B281E526,
        GROUP_NAME,
        "count_rust_date_s_s_04780ac2b281e526"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04780ac2b281e526)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04780ac2b281e526)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04780ac2b281e526)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04780ac2b281e526)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04780ac2b281e526)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04780ac2b281e526)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04780ac2b281e526)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04780ac2b281e526)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04780ac2b281e526)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04780ac2b281e526)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04780ac2b281e526)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04780ac2b281e526)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04780ac2b281e526)]
    fn rust_04780ac2b281e526(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04780ac2b281e526"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04780ac2b281e526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04780AC2B281E526,
        GROUP_NAME,
        "count_rust_date_s_s_04780ac2b281e526"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04780ac2b281e526)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04780ac2b281e526)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04780ac2b281e526)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04780ac2b281e526)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04780ac2b281e526)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04780ac2b281e526)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04780ac2b281e526)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04780ac2b281e526)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04780ac2b281e526)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04780ac2b281e526)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04780ac2b281e526)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04780ac2b281e526)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04780ac2b281e526)]
    fn reference_04780ac2b281e526(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04780ac2b281e526"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08183bd93e979db1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08183BD93E979DB1,
        GROUP_NAME,
        "count_pcre_buildtime_s_s_08183bd93e979db1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08183bd93e979db1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08183bd93e979db1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08183bd93e979db1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08183bd93e979db1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08183bd93e979db1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08183bd93e979db1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08183bd93e979db1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08183bd93e979db1)]
    #[bench::space_run(args = (8usize), setup = setup_native_08183bd93e979db1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08183bd93e979db1)]
    #[bench::alternating(args = (10usize), setup = setup_native_08183bd93e979db1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08183bd93e979db1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08183bd93e979db1)]
    fn native_08183bd93e979db1(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08183bd93e979db1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08183bd93e979db1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08183BD93E979DB1,
        GROUP_NAME,
        "count_rust_buildtime_s_s_08183bd93e979db1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08183bd93e979db1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08183bd93e979db1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08183bd93e979db1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08183bd93e979db1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08183bd93e979db1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08183bd93e979db1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08183bd93e979db1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08183bd93e979db1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08183bd93e979db1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08183bd93e979db1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08183bd93e979db1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08183bd93e979db1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08183bd93e979db1)]
    fn rust_08183bd93e979db1(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08183bd93e979db1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08183bd93e979db1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08183BD93E979DB1,
        GROUP_NAME,
        "count_rust_buildtime_s_s_08183bd93e979db1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08183bd93e979db1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08183bd93e979db1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08183bd93e979db1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08183bd93e979db1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08183bd93e979db1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08183bd93e979db1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08183bd93e979db1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08183bd93e979db1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08183bd93e979db1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08183bd93e979db1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08183bd93e979db1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08183bd93e979db1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08183bd93e979db1)]
    fn reference_08183bd93e979db1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08183bd93e979db1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e2ee39c1f7b97dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E2EE39C1F7B97DC,
        GROUP_NAME,
        "count_pcre_fgenesh_mrna_s_d_0e2ee39c1f7b97dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e2ee39c1f7b97dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e2ee39c1f7b97dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e2ee39c1f7b97dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e2ee39c1f7b97dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e2ee39c1f7b97dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e2ee39c1f7b97dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e2ee39c1f7b97dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e2ee39c1f7b97dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e2ee39c1f7b97dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e2ee39c1f7b97dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e2ee39c1f7b97dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e2ee39c1f7b97dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e2ee39c1f7b97dc)]
    fn native_0e2ee39c1f7b97dc(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e2ee39c1f7b97dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e2ee39c1f7b97dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E2EE39C1F7B97DC,
        GROUP_NAME,
        "count_rust_fgenesh_mrna_s_d_0e2ee39c1f7b97dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e2ee39c1f7b97dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e2ee39c1f7b97dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e2ee39c1f7b97dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e2ee39c1f7b97dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e2ee39c1f7b97dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e2ee39c1f7b97dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e2ee39c1f7b97dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e2ee39c1f7b97dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e2ee39c1f7b97dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e2ee39c1f7b97dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e2ee39c1f7b97dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e2ee39c1f7b97dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e2ee39c1f7b97dc)]
    fn rust_0e2ee39c1f7b97dc(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e2ee39c1f7b97dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e2ee39c1f7b97dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E2EE39C1F7B97DC,
        GROUP_NAME,
        "count_rust_fgenesh_mrna_s_d_0e2ee39c1f7b97dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e2ee39c1f7b97dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e2ee39c1f7b97dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e2ee39c1f7b97dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e2ee39c1f7b97dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e2ee39c1f7b97dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e2ee39c1f7b97dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e2ee39c1f7b97dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e2ee39c1f7b97dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e2ee39c1f7b97dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e2ee39c1f7b97dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e2ee39c1f7b97dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e2ee39c1f7b97dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e2ee39c1f7b97dc)]
    fn reference_0e2ee39c1f7b97dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e2ee39c1f7b97dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_156fc49437e672f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_156FC49437E672F4,
        GROUP_NAME,
        "count_pcre_asha_256_hash_s_156fc49437e672f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_156fc49437e672f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_156fc49437e672f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_156fc49437e672f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_156fc49437e672f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_156fc49437e672f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_156fc49437e672f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_156fc49437e672f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_156fc49437e672f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_156fc49437e672f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_156fc49437e672f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_156fc49437e672f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_156fc49437e672f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_156fc49437e672f4)]
    fn native_156fc49437e672f4(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_156fc49437e672f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_156fc49437e672f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_156FC49437E672F4,
        GROUP_NAME,
        "count_rust_asha_256_hash_s_156fc49437e672f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_156fc49437e672f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_156fc49437e672f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_156fc49437e672f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_156fc49437e672f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_156fc49437e672f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_156fc49437e672f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_156fc49437e672f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_156fc49437e672f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_156fc49437e672f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_156fc49437e672f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_156fc49437e672f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_156fc49437e672f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_156fc49437e672f4)]
    fn rust_156fc49437e672f4(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_156fc49437e672f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_156fc49437e672f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_156FC49437E672F4,
        GROUP_NAME,
        "count_rust_asha_256_hash_s_156fc49437e672f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_156fc49437e672f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_156fc49437e672f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_156fc49437e672f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_156fc49437e672f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_156fc49437e672f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_156fc49437e672f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_156fc49437e672f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_156fc49437e672f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_156fc49437e672f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_156fc49437e672f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_156fc49437e672f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_156fc49437e672f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_156fc49437e672f4)]
    fn reference_156fc49437e672f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_156fc49437e672f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f8f889180c7b114(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F8F889180C7B114,
        GROUP_NAME,
        "count_pcre_svn_revision_s_s_3f8f889180c7b114"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f8f889180c7b114)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f8f889180c7b114)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f8f889180c7b114)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f8f889180c7b114)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f8f889180c7b114)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f8f889180c7b114)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f8f889180c7b114)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f8f889180c7b114)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f8f889180c7b114)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f8f889180c7b114)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f8f889180c7b114)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f8f889180c7b114)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f8f889180c7b114)]
    fn native_3f8f889180c7b114(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f8f889180c7b114"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f8f889180c7b114(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F8F889180C7B114,
        GROUP_NAME,
        "count_rust_svn_revision_s_s_3f8f889180c7b114"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f8f889180c7b114)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f8f889180c7b114)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f8f889180c7b114)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f8f889180c7b114)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f8f889180c7b114)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f8f889180c7b114)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f8f889180c7b114)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f8f889180c7b114)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f8f889180c7b114)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f8f889180c7b114)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f8f889180c7b114)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f8f889180c7b114)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f8f889180c7b114)]
    fn rust_3f8f889180c7b114(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f8f889180c7b114"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f8f889180c7b114(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F8F889180C7B114,
        GROUP_NAME,
        "count_rust_svn_revision_s_s_3f8f889180c7b114"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f8f889180c7b114)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f8f889180c7b114)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f8f889180c7b114)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f8f889180c7b114)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f8f889180c7b114)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f8f889180c7b114)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f8f889180c7b114)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f8f889180c7b114)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f8f889180c7b114)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f8f889180c7b114)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f8f889180c7b114)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f8f889180c7b114)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f8f889180c7b114)]
    fn reference_3f8f889180c7b114(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f8f889180c7b114"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a9655a7950546c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A9655A7950546C2,
        GROUP_NAME,
        "count_pcre_content_length_s_d_4a9655a7950546c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a9655a7950546c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a9655a7950546c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a9655a7950546c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a9655a7950546c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a9655a7950546c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a9655a7950546c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a9655a7950546c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a9655a7950546c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a9655a7950546c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a9655a7950546c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a9655a7950546c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a9655a7950546c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a9655a7950546c2)]
    fn native_4a9655a7950546c2(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a9655a7950546c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a9655a7950546c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A9655A7950546C2,
        GROUP_NAME,
        "count_rust_content_length_s_d_4a9655a7950546c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a9655a7950546c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a9655a7950546c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a9655a7950546c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a9655a7950546c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a9655a7950546c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a9655a7950546c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a9655a7950546c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a9655a7950546c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a9655a7950546c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a9655a7950546c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a9655a7950546c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a9655a7950546c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a9655a7950546c2)]
    fn rust_4a9655a7950546c2(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a9655a7950546c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a9655a7950546c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A9655A7950546C2,
        GROUP_NAME,
        "count_rust_content_length_s_d_4a9655a7950546c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a9655a7950546c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a9655a7950546c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a9655a7950546c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a9655a7950546c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a9655a7950546c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a9655a7950546c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a9655a7950546c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a9655a7950546c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a9655a7950546c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a9655a7950546c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a9655a7950546c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a9655a7950546c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a9655a7950546c2)]
    fn reference_4a9655a7950546c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a9655a7950546c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1340185ddfeee13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1340185DDFEEE13,
        GROUP_NAME,
        "count_rust_location_s_b1340185ddfeee13"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1340185ddfeee13)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1340185ddfeee13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1340185ddfeee13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1340185ddfeee13)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1340185ddfeee13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1340185ddfeee13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1340185ddfeee13)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1340185ddfeee13)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1340185ddfeee13)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1340185ddfeee13)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1340185ddfeee13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1340185ddfeee13)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1340185ddfeee13)]
    fn rust_b1340185ddfeee13(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1340185ddfeee13"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1340185ddfeee13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1340185DDFEEE13,
        GROUP_NAME,
        "count_rust_location_s_b1340185ddfeee13"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1340185ddfeee13)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1340185ddfeee13)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1340185ddfeee13)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1340185ddfeee13)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1340185ddfeee13)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1340185ddfeee13)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1340185ddfeee13)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1340185ddfeee13)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1340185ddfeee13)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1340185ddfeee13)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1340185ddfeee13)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1340185ddfeee13)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1340185ddfeee13)]
    fn reference_b1340185ddfeee13(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1340185ddfeee13"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f75ede3ebc7dd8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1F75EDE3EBC7DD8F, GROUP_NAME, "count_pcre_s_s_1f75ede3ebc7dd8f")]
    #[bench::empty(args = (0usize), setup = setup_native_1f75ede3ebc7dd8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f75ede3ebc7dd8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f75ede3ebc7dd8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f75ede3ebc7dd8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f75ede3ebc7dd8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f75ede3ebc7dd8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f75ede3ebc7dd8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f75ede3ebc7dd8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f75ede3ebc7dd8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f75ede3ebc7dd8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f75ede3ebc7dd8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f75ede3ebc7dd8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f75ede3ebc7dd8f)]
    fn native_1f75ede3ebc7dd8f(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f75ede3ebc7dd8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f75ede3ebc7dd8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1F75EDE3EBC7DD8F, GROUP_NAME, "count_rust_s_s_1f75ede3ebc7dd8f")]
    #[bench::empty(args = (0usize), setup = setup_rust_1f75ede3ebc7dd8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f75ede3ebc7dd8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f75ede3ebc7dd8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f75ede3ebc7dd8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f75ede3ebc7dd8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f75ede3ebc7dd8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f75ede3ebc7dd8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f75ede3ebc7dd8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f75ede3ebc7dd8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f75ede3ebc7dd8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f75ede3ebc7dd8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f75ede3ebc7dd8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f75ede3ebc7dd8f)]
    fn rust_1f75ede3ebc7dd8f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f75ede3ebc7dd8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f75ede3ebc7dd8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F75EDE3EBC7DD8F,
        GROUP_NAME,
        "count_rust_s_s_1f75ede3ebc7dd8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f75ede3ebc7dd8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f75ede3ebc7dd8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f75ede3ebc7dd8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f75ede3ebc7dd8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f75ede3ebc7dd8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f75ede3ebc7dd8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f75ede3ebc7dd8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f75ede3ebc7dd8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f75ede3ebc7dd8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f75ede3ebc7dd8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f75ede3ebc7dd8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f75ede3ebc7dd8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f75ede3ebc7dd8f)]
    fn reference_1f75ede3ebc7dd8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f75ede3ebc7dd8f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b4c1c67a0933558(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B4C1C67A0933558,
        GROUP_NAME,
        "count_pcre_s_s_s_7b4c1c67a0933558"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b4c1c67a0933558)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b4c1c67a0933558)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b4c1c67a0933558)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b4c1c67a0933558)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b4c1c67a0933558)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b4c1c67a0933558)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b4c1c67a0933558)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b4c1c67a0933558)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b4c1c67a0933558)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b4c1c67a0933558)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b4c1c67a0933558)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b4c1c67a0933558)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b4c1c67a0933558)]
    fn native_7b4c1c67a0933558(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b4c1c67a0933558"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b4c1c67a0933558(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7B4C1C67A0933558, GROUP_NAME, "count_rust_s_s_s_7b4c1c67a0933558")]
    #[bench::empty(args = (0usize), setup = setup_rust_7b4c1c67a0933558)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b4c1c67a0933558)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b4c1c67a0933558)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b4c1c67a0933558)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b4c1c67a0933558)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b4c1c67a0933558)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b4c1c67a0933558)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b4c1c67a0933558)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b4c1c67a0933558)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b4c1c67a0933558)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b4c1c67a0933558)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b4c1c67a0933558)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b4c1c67a0933558)]
    fn rust_7b4c1c67a0933558(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b4c1c67a0933558"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b4c1c67a0933558(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B4C1C67A0933558,
        GROUP_NAME,
        "count_rust_s_s_s_7b4c1c67a0933558"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b4c1c67a0933558)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b4c1c67a0933558)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b4c1c67a0933558)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b4c1c67a0933558)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b4c1c67a0933558)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b4c1c67a0933558)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b4c1c67a0933558)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b4c1c67a0933558)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b4c1c67a0933558)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b4c1c67a0933558)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b4c1c67a0933558)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b4c1c67a0933558)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b4c1c67a0933558)]
    fn reference_7b4c1c67a0933558(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b4c1c67a0933558"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2966f2b3b544de14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2966F2B3B544DE14,
        GROUP_NAME,
        "count_pcre_s_w_s_s_2966f2b3b544de14"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2966f2b3b544de14)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2966f2b3b544de14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2966f2b3b544de14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2966f2b3b544de14)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2966f2b3b544de14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2966f2b3b544de14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2966f2b3b544de14)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2966f2b3b544de14)]
    #[bench::space_run(args = (8usize), setup = setup_native_2966f2b3b544de14)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2966f2b3b544de14)]
    #[bench::alternating(args = (10usize), setup = setup_native_2966f2b3b544de14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2966f2b3b544de14)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2966f2b3b544de14)]
    fn native_2966f2b3b544de14(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2966f2b3b544de14"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2966f2b3b544de14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2966F2B3B544DE14,
        GROUP_NAME,
        "count_rust_s_w_s_s_2966f2b3b544de14"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2966f2b3b544de14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2966f2b3b544de14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2966f2b3b544de14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2966f2b3b544de14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2966f2b3b544de14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2966f2b3b544de14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2966f2b3b544de14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2966f2b3b544de14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2966f2b3b544de14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2966f2b3b544de14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2966f2b3b544de14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2966f2b3b544de14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2966f2b3b544de14)]
    fn rust_2966f2b3b544de14(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2966f2b3b544de14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2966f2b3b544de14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2966F2B3B544DE14,
        GROUP_NAME,
        "count_rust_s_w_s_s_2966f2b3b544de14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2966f2b3b544de14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2966f2b3b544de14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2966f2b3b544de14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2966f2b3b544de14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2966f2b3b544de14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2966f2b3b544de14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2966f2b3b544de14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2966f2b3b544de14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2966f2b3b544de14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2966f2b3b544de14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2966f2b3b544de14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2966f2b3b544de14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2966f2b3b544de14)]
    fn reference_2966f2b3b544de14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2966f2b3b544de14"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37ea5de2a2b284d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37EA5DE2A2B284D0,
        GROUP_NAME,
        "count_rust_include_s_37ea5de2a2b284d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37ea5de2a2b284d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37ea5de2a2b284d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37ea5de2a2b284d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37ea5de2a2b284d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37ea5de2a2b284d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37ea5de2a2b284d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37ea5de2a2b284d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37ea5de2a2b284d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37ea5de2a2b284d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37ea5de2a2b284d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37ea5de2a2b284d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37ea5de2a2b284d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37ea5de2a2b284d0)]
    fn rust_37ea5de2a2b284d0(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37ea5de2a2b284d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37ea5de2a2b284d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37EA5DE2A2B284D0,
        GROUP_NAME,
        "count_rust_include_s_37ea5de2a2b284d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37ea5de2a2b284d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37ea5de2a2b284d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37ea5de2a2b284d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37ea5de2a2b284d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37ea5de2a2b284d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37ea5de2a2b284d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37ea5de2a2b284d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37ea5de2a2b284d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37ea5de2a2b284d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37ea5de2a2b284d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37ea5de2a2b284d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37ea5de2a2b284d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37ea5de2a2b284d0)]
    fn reference_37ea5de2a2b284d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37ea5de2a2b284d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56d8eb5141d71a24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56D8EB5141D71A24,
        GROUP_NAME,
        "count_rust_10_13_d_56d8eb5141d71a24"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56d8eb5141d71a24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56d8eb5141d71a24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56d8eb5141d71a24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56d8eb5141d71a24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56d8eb5141d71a24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56d8eb5141d71a24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56d8eb5141d71a24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56d8eb5141d71a24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56d8eb5141d71a24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56d8eb5141d71a24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56d8eb5141d71a24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56d8eb5141d71a24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56d8eb5141d71a24)]
    fn rust_56d8eb5141d71a24(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56d8eb5141d71a24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56d8eb5141d71a24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56D8EB5141D71A24,
        GROUP_NAME,
        "count_rust_10_13_d_56d8eb5141d71a24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56d8eb5141d71a24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56d8eb5141d71a24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56d8eb5141d71a24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56d8eb5141d71a24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56d8eb5141d71a24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56d8eb5141d71a24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56d8eb5141d71a24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56d8eb5141d71a24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56d8eb5141d71a24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56d8eb5141d71a24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56d8eb5141d71a24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56d8eb5141d71a24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56d8eb5141d71a24)]
    fn reference_56d8eb5141d71a24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56d8eb5141d71a24"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7000230b7a61ae94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7000230B7A61AE94,
        GROUP_NAME,
        "count_rust_upgrading_7000230b7a61ae94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7000230b7a61ae94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7000230b7a61ae94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7000230b7a61ae94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7000230b7a61ae94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7000230b7a61ae94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7000230b7a61ae94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7000230b7a61ae94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7000230b7a61ae94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7000230b7a61ae94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7000230b7a61ae94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7000230b7a61ae94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7000230b7a61ae94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7000230b7a61ae94)]
    fn rust_7000230b7a61ae94(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7000230b7a61ae94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7000230b7a61ae94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7000230B7A61AE94,
        GROUP_NAME,
        "count_rust_upgrading_7000230b7a61ae94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7000230b7a61ae94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7000230b7a61ae94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7000230b7a61ae94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7000230b7a61ae94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7000230b7a61ae94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7000230b7a61ae94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7000230b7a61ae94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7000230b7a61ae94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7000230b7a61ae94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7000230b7a61ae94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7000230b7a61ae94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7000230b7a61ae94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7000230b7a61ae94)]
    fn reference_7000230b7a61ae94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7000230b7a61ae94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70161d9e53bca37a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70161D9E53BCA37A,
        GROUP_NAME,
        "count_rust_create_or_replace_70161d9e53bca37a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70161d9e53bca37a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70161d9e53bca37a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70161d9e53bca37a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70161d9e53bca37a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70161d9e53bca37a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70161d9e53bca37a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70161d9e53bca37a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70161d9e53bca37a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70161d9e53bca37a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70161d9e53bca37a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70161d9e53bca37a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70161d9e53bca37a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70161d9e53bca37a)]
    fn rust_70161d9e53bca37a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70161d9e53bca37a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70161d9e53bca37a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70161D9E53BCA37A,
        GROUP_NAME,
        "count_rust_create_or_replace_70161d9e53bca37a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70161d9e53bca37a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70161d9e53bca37a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70161d9e53bca37a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70161d9e53bca37a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70161d9e53bca37a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70161d9e53bca37a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70161d9e53bca37a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70161d9e53bca37a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70161d9e53bca37a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70161d9e53bca37a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70161d9e53bca37a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70161d9e53bca37a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70161d9e53bca37a)]
    fn reference_70161d9e53bca37a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70161d9e53bca37a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7162fc55c5c39963(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7162FC55C5C39963,
        GROUP_NAME,
        "count_rust_10_12_d_7162fc55c5c39963"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7162fc55c5c39963)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7162fc55c5c39963)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7162fc55c5c39963)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7162fc55c5c39963)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7162fc55c5c39963)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7162fc55c5c39963)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7162fc55c5c39963)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7162fc55c5c39963)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7162fc55c5c39963)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7162fc55c5c39963)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7162fc55c5c39963)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7162fc55c5c39963)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7162fc55c5c39963)]
    fn rust_7162fc55c5c39963(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7162fc55c5c39963"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7162fc55c5c39963(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7162FC55C5C39963,
        GROUP_NAME,
        "count_rust_10_12_d_7162fc55c5c39963"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7162fc55c5c39963)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7162fc55c5c39963)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7162fc55c5c39963)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7162fc55c5c39963)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7162fc55c5c39963)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7162fc55c5c39963)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7162fc55c5c39963)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7162fc55c5c39963)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7162fc55c5c39963)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7162fc55c5c39963)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7162fc55c5c39963)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7162fc55c5c39963)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7162fc55c5c39963)]
    fn reference_7162fc55c5c39963(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7162fc55c5c39963"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1e9eafe8442eff5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1E9EAFE8442EFF5,
        GROUP_NAME,
        "count_rust_10_14_d_a1e9eafe8442eff5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1e9eafe8442eff5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1e9eafe8442eff5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1e9eafe8442eff5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1e9eafe8442eff5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1e9eafe8442eff5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1e9eafe8442eff5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1e9eafe8442eff5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1e9eafe8442eff5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1e9eafe8442eff5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1e9eafe8442eff5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1e9eafe8442eff5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1e9eafe8442eff5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1e9eafe8442eff5)]
    fn rust_a1e9eafe8442eff5(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1e9eafe8442eff5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1e9eafe8442eff5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1E9EAFE8442EFF5,
        GROUP_NAME,
        "count_rust_10_14_d_a1e9eafe8442eff5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1e9eafe8442eff5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1e9eafe8442eff5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1e9eafe8442eff5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1e9eafe8442eff5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1e9eafe8442eff5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1e9eafe8442eff5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1e9eafe8442eff5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1e9eafe8442eff5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1e9eafe8442eff5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1e9eafe8442eff5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1e9eafe8442eff5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1e9eafe8442eff5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1e9eafe8442eff5)]
    fn reference_a1e9eafe8442eff5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1e9eafe8442eff5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca6d2b16b914b727(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA6D2B16B914B727,
        GROUP_NAME,
        "count_rust_valid_requests_s_ca6d2b16b914b727"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca6d2b16b914b727)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca6d2b16b914b727)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca6d2b16b914b727)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca6d2b16b914b727)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca6d2b16b914b727)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca6d2b16b914b727)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca6d2b16b914b727)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca6d2b16b914b727)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca6d2b16b914b727)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca6d2b16b914b727)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca6d2b16b914b727)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca6d2b16b914b727)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca6d2b16b914b727)]
    fn rust_ca6d2b16b914b727(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca6d2b16b914b727"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca6d2b16b914b727(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA6D2B16B914B727,
        GROUP_NAME,
        "count_rust_valid_requests_s_ca6d2b16b914b727"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca6d2b16b914b727)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca6d2b16b914b727)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca6d2b16b914b727)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca6d2b16b914b727)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca6d2b16b914b727)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca6d2b16b914b727)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca6d2b16b914b727)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca6d2b16b914b727)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca6d2b16b914b727)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca6d2b16b914b727)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca6d2b16b914b727)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca6d2b16b914b727)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca6d2b16b914b727)]
    fn reference_ca6d2b16b914b727(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca6d2b16b914b727"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f0a81bcc3aa1c79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F0A81BCC3AA1C79,
        GROUP_NAME,
        "count_rust_acartfile_z_2f0a81bcc3aa1c79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f0a81bcc3aa1c79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f0a81bcc3aa1c79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f0a81bcc3aa1c79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f0a81bcc3aa1c79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f0a81bcc3aa1c79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f0a81bcc3aa1c79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f0a81bcc3aa1c79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f0a81bcc3aa1c79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f0a81bcc3aa1c79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f0a81bcc3aa1c79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f0a81bcc3aa1c79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f0a81bcc3aa1c79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f0a81bcc3aa1c79)]
    fn rust_2f0a81bcc3aa1c79(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f0a81bcc3aa1c79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f0a81bcc3aa1c79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F0A81BCC3AA1C79,
        GROUP_NAME,
        "count_rust_acartfile_z_2f0a81bcc3aa1c79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f0a81bcc3aa1c79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f0a81bcc3aa1c79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f0a81bcc3aa1c79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f0a81bcc3aa1c79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f0a81bcc3aa1c79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f0a81bcc3aa1c79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f0a81bcc3aa1c79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f0a81bcc3aa1c79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f0a81bcc3aa1c79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f0a81bcc3aa1c79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f0a81bcc3aa1c79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f0a81bcc3aa1c79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f0a81bcc3aa1c79)]
    fn reference_2f0a81bcc3aa1c79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f0a81bcc3aa1c79"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57550949d7693b36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57550949D7693B36,
        GROUP_NAME,
        "count_pcre_https_n_r_57550949d7693b36"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57550949d7693b36)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57550949d7693b36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57550949d7693b36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57550949d7693b36)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57550949d7693b36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57550949d7693b36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57550949d7693b36)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57550949d7693b36)]
    #[bench::space_run(args = (8usize), setup = setup_native_57550949d7693b36)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57550949d7693b36)]
    #[bench::alternating(args = (10usize), setup = setup_native_57550949d7693b36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57550949d7693b36)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57550949d7693b36)]
    fn native_57550949d7693b36(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57550949d7693b36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57550949d7693b36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57550949D7693B36,
        GROUP_NAME,
        "count_rust_https_n_r_57550949d7693b36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57550949d7693b36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57550949d7693b36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57550949d7693b36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57550949d7693b36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57550949d7693b36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57550949d7693b36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57550949d7693b36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57550949d7693b36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57550949d7693b36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57550949d7693b36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57550949d7693b36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57550949d7693b36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57550949d7693b36)]
    fn rust_57550949d7693b36(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57550949d7693b36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57550949d7693b36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57550949D7693B36,
        GROUP_NAME,
        "count_rust_https_n_r_57550949d7693b36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57550949d7693b36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57550949d7693b36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57550949d7693b36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57550949d7693b36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57550949d7693b36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57550949d7693b36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57550949d7693b36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57550949d7693b36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57550949d7693b36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57550949d7693b36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57550949d7693b36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57550949d7693b36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57550949d7693b36)]
    fn reference_57550949d7693b36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57550949d7693b36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62cf867b96ad5973(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62CF867B96AD5973,
        GROUP_NAME,
        "count_pcre_version_2_1_s_62cf867b96ad5973"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62cf867b96ad5973)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62cf867b96ad5973)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62cf867b96ad5973)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62cf867b96ad5973)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62cf867b96ad5973)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62cf867b96ad5973)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62cf867b96ad5973)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62cf867b96ad5973)]
    #[bench::space_run(args = (8usize), setup = setup_native_62cf867b96ad5973)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62cf867b96ad5973)]
    #[bench::alternating(args = (10usize), setup = setup_native_62cf867b96ad5973)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62cf867b96ad5973)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62cf867b96ad5973)]
    fn native_62cf867b96ad5973(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62cf867b96ad5973"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62cf867b96ad5973(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62CF867B96AD5973,
        GROUP_NAME,
        "count_rust_version_2_1_s_62cf867b96ad5973"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62cf867b96ad5973)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62cf867b96ad5973)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62cf867b96ad5973)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62cf867b96ad5973)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62cf867b96ad5973)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62cf867b96ad5973)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62cf867b96ad5973)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62cf867b96ad5973)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62cf867b96ad5973)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62cf867b96ad5973)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62cf867b96ad5973)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62cf867b96ad5973)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62cf867b96ad5973)]
    fn rust_62cf867b96ad5973(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62cf867b96ad5973"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62cf867b96ad5973(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62CF867B96AD5973,
        GROUP_NAME,
        "count_rust_version_2_1_s_62cf867b96ad5973"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62cf867b96ad5973)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62cf867b96ad5973)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62cf867b96ad5973)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62cf867b96ad5973)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62cf867b96ad5973)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62cf867b96ad5973)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62cf867b96ad5973)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62cf867b96ad5973)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62cf867b96ad5973)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62cf867b96ad5973)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62cf867b96ad5973)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62cf867b96ad5973)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62cf867b96ad5973)]
    fn reference_62cf867b96ad5973(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62cf867b96ad5973"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9227449ae5003d7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9227449AE5003D7D,
        GROUP_NAME,
        "count_rust_acontributing_z_9227449ae5003d7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9227449ae5003d7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9227449ae5003d7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9227449ae5003d7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9227449ae5003d7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9227449ae5003d7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9227449ae5003d7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9227449ae5003d7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9227449ae5003d7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9227449ae5003d7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9227449ae5003d7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9227449ae5003d7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9227449ae5003d7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9227449ae5003d7d)]
    fn rust_9227449ae5003d7d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9227449ae5003d7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9227449ae5003d7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9227449AE5003D7D,
        GROUP_NAME,
        "count_rust_acontributing_z_9227449ae5003d7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9227449ae5003d7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9227449ae5003d7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9227449ae5003d7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9227449ae5003d7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9227449ae5003d7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9227449ae5003d7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9227449ae5003d7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9227449ae5003d7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9227449ae5003d7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9227449ae5003d7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9227449ae5003d7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9227449ae5003d7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9227449ae5003d7d)]
    fn reference_9227449ae5003d7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9227449ae5003d7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17b2e14504374e35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17B2E14504374E35,
        GROUP_NAME,
        "count_rust_glimmer_s_s_version_17b2e14504374e35"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17b2e14504374e35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17b2e14504374e35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17b2e14504374e35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17b2e14504374e35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17b2e14504374e35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17b2e14504374e35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17b2e14504374e35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17b2e14504374e35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17b2e14504374e35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17b2e14504374e35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17b2e14504374e35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17b2e14504374e35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17b2e14504374e35)]
    fn rust_17b2e14504374e35(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17b2e14504374e35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17b2e14504374e35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17B2E14504374E35,
        GROUP_NAME,
        "count_rust_glimmer_s_s_version_17b2e14504374e35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17b2e14504374e35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17b2e14504374e35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17b2e14504374e35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17b2e14504374e35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17b2e14504374e35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17b2e14504374e35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17b2e14504374e35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17b2e14504374e35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17b2e14504374e35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17b2e14504374e35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17b2e14504374e35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17b2e14504374e35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17b2e14504374e35)]
    fn reference_17b2e14504374e35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17b2e14504374e35"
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
                criterion::BenchmarkId::new(RUST_186908AD877D1273.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_186908ad877d1273(regime);
                    bencher.iter(|| rust_186908ad877d1273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_186908AD877D1273.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_186908ad877d1273(regime);
                    bencher.iter(|| reference_186908ad877d1273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED6848C73F5D5ED2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed6848c73f5d5ed2(regime);
                    bencher.iter(|| native_ed6848c73f5d5ed2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED6848C73F5D5ED2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed6848c73f5d5ed2(regime);
                    bencher.iter(|| rust_ed6848c73f5d5ed2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED6848C73F5D5ED2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed6848c73f5d5ed2(regime);
                    bencher.iter(|| reference_ed6848c73f5d5ed2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AECFD155B8DA0566.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aecfd155b8da0566(regime);
                    bencher.iter(|| rust_aecfd155b8da0566(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AECFD155B8DA0566.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aecfd155b8da0566(regime);
                    bencher.iter(|| reference_aecfd155b8da0566(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF4A87F664F675CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf4a87f664f675cf(regime);
                    bencher.iter(|| rust_bf4a87f664f675cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF4A87F664F675CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf4a87f664f675cf(regime);
                    bencher.iter(|| reference_bf4a87f664f675cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3AB642EB809D479.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3ab642eb809d479(regime);
                    bencher.iter(|| native_d3ab642eb809d479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3AB642EB809D479.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3ab642eb809d479(regime);
                    bencher.iter(|| rust_d3ab642eb809d479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3AB642EB809D479.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3ab642eb809d479(regime);
                    bencher.iter(|| reference_d3ab642eb809d479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BCDF4D1F6E8CFB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bcdf4d1f6e8cfb2(regime);
                    bencher.iter(|| rust_4bcdf4d1f6e8cfb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BCDF4D1F6E8CFB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bcdf4d1f6e8cfb2(regime);
                    bencher.iter(|| reference_4bcdf4d1f6e8cfb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4998094F386DD409.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4998094f386dd409(regime);
                    bencher.iter(|| rust_4998094f386dd409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4998094F386DD409.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4998094f386dd409(regime);
                    bencher.iter(|| reference_4998094f386dd409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5874CB49EFF2CB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5874cb49eff2cb5(regime);
                    bencher.iter(|| rust_f5874cb49eff2cb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5874CB49EFF2CB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5874cb49eff2cb5(regime);
                    bencher.iter(|| reference_f5874cb49eff2cb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11F5A6C8D2AAF10C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11f5a6c8d2aaf10c(regime);
                    bencher.iter(|| native_11f5a6c8d2aaf10c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11F5A6C8D2AAF10C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11f5a6c8d2aaf10c(regime);
                    bencher.iter(|| rust_11f5a6c8d2aaf10c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11F5A6C8D2AAF10C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11f5a6c8d2aaf10c(regime);
                    bencher.iter(|| reference_11f5a6c8d2aaf10c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB2FB5A8B4D10EF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db2fb5a8b4d10ef6(regime);
                    bencher.iter(|| rust_db2fb5a8b4d10ef6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB2FB5A8B4D10EF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db2fb5a8b4d10ef6(regime);
                    bencher.iter(|| reference_db2fb5a8b4d10ef6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_04780AC2B281E526.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_04780ac2b281e526(regime);
                    bencher.iter(|| native_04780ac2b281e526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04780AC2B281E526.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04780ac2b281e526(regime);
                    bencher.iter(|| rust_04780ac2b281e526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04780AC2B281E526.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04780ac2b281e526(regime);
                    bencher.iter(|| reference_04780ac2b281e526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08183BD93E979DB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08183bd93e979db1(regime);
                    bencher.iter(|| native_08183bd93e979db1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08183BD93E979DB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08183bd93e979db1(regime);
                    bencher.iter(|| rust_08183bd93e979db1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08183BD93E979DB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08183bd93e979db1(regime);
                    bencher.iter(|| reference_08183bd93e979db1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E2EE39C1F7B97DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e2ee39c1f7b97dc(regime);
                    bencher.iter(|| native_0e2ee39c1f7b97dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E2EE39C1F7B97DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e2ee39c1f7b97dc(regime);
                    bencher.iter(|| rust_0e2ee39c1f7b97dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E2EE39C1F7B97DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e2ee39c1f7b97dc(regime);
                    bencher.iter(|| reference_0e2ee39c1f7b97dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_156FC49437E672F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_156fc49437e672f4(regime);
                    bencher.iter(|| native_156fc49437e672f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_156FC49437E672F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_156fc49437e672f4(regime);
                    bencher.iter(|| rust_156fc49437e672f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_156FC49437E672F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_156fc49437e672f4(regime);
                    bencher.iter(|| reference_156fc49437e672f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F8F889180C7B114.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f8f889180c7b114(regime);
                    bencher.iter(|| native_3f8f889180c7b114(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F8F889180C7B114.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f8f889180c7b114(regime);
                    bencher.iter(|| rust_3f8f889180c7b114(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F8F889180C7B114.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f8f889180c7b114(regime);
                    bencher.iter(|| reference_3f8f889180c7b114(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A9655A7950546C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a9655a7950546c2(regime);
                    bencher.iter(|| native_4a9655a7950546c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A9655A7950546C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a9655a7950546c2(regime);
                    bencher.iter(|| rust_4a9655a7950546c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A9655A7950546C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a9655a7950546c2(regime);
                    bencher.iter(|| reference_4a9655a7950546c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1340185DDFEEE13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1340185ddfeee13(regime);
                    bencher.iter(|| rust_b1340185ddfeee13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1340185DDFEEE13.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1340185ddfeee13(regime);
                    bencher.iter(|| reference_b1340185ddfeee13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F75EDE3EBC7DD8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f75ede3ebc7dd8f(regime);
                    bencher.iter(|| native_1f75ede3ebc7dd8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F75EDE3EBC7DD8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f75ede3ebc7dd8f(regime);
                    bencher.iter(|| rust_1f75ede3ebc7dd8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F75EDE3EBC7DD8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f75ede3ebc7dd8f(regime);
                    bencher.iter(|| reference_1f75ede3ebc7dd8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B4C1C67A0933558.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b4c1c67a0933558(regime);
                    bencher.iter(|| native_7b4c1c67a0933558(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B4C1C67A0933558.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b4c1c67a0933558(regime);
                    bencher.iter(|| rust_7b4c1c67a0933558(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B4C1C67A0933558.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b4c1c67a0933558(regime);
                    bencher.iter(|| reference_7b4c1c67a0933558(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2966F2B3B544DE14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2966f2b3b544de14(regime);
                    bencher.iter(|| native_2966f2b3b544de14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2966F2B3B544DE14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2966f2b3b544de14(regime);
                    bencher.iter(|| rust_2966f2b3b544de14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2966F2B3B544DE14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2966f2b3b544de14(regime);
                    bencher.iter(|| reference_2966f2b3b544de14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37EA5DE2A2B284D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37ea5de2a2b284d0(regime);
                    bencher.iter(|| rust_37ea5de2a2b284d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37EA5DE2A2B284D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37ea5de2a2b284d0(regime);
                    bencher.iter(|| reference_37ea5de2a2b284d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56D8EB5141D71A24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56d8eb5141d71a24(regime);
                    bencher.iter(|| rust_56d8eb5141d71a24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56D8EB5141D71A24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56d8eb5141d71a24(regime);
                    bencher.iter(|| reference_56d8eb5141d71a24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7000230B7A61AE94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7000230b7a61ae94(regime);
                    bencher.iter(|| rust_7000230b7a61ae94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7000230B7A61AE94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7000230b7a61ae94(regime);
                    bencher.iter(|| reference_7000230b7a61ae94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70161D9E53BCA37A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70161d9e53bca37a(regime);
                    bencher.iter(|| rust_70161d9e53bca37a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70161D9E53BCA37A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70161d9e53bca37a(regime);
                    bencher.iter(|| reference_70161d9e53bca37a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7162FC55C5C39963.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7162fc55c5c39963(regime);
                    bencher.iter(|| rust_7162fc55c5c39963(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7162FC55C5C39963.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7162fc55c5c39963(regime);
                    bencher.iter(|| reference_7162fc55c5c39963(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1E9EAFE8442EFF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1e9eafe8442eff5(regime);
                    bencher.iter(|| rust_a1e9eafe8442eff5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1E9EAFE8442EFF5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1e9eafe8442eff5(regime);
                    bencher.iter(|| reference_a1e9eafe8442eff5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA6D2B16B914B727.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca6d2b16b914b727(regime);
                    bencher.iter(|| rust_ca6d2b16b914b727(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA6D2B16B914B727.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca6d2b16b914b727(regime);
                    bencher.iter(|| reference_ca6d2b16b914b727(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F0A81BCC3AA1C79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f0a81bcc3aa1c79(regime);
                    bencher.iter(|| rust_2f0a81bcc3aa1c79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F0A81BCC3AA1C79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f0a81bcc3aa1c79(regime);
                    bencher.iter(|| reference_2f0a81bcc3aa1c79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57550949D7693B36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57550949d7693b36(regime);
                    bencher.iter(|| native_57550949d7693b36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57550949D7693B36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57550949d7693b36(regime);
                    bencher.iter(|| rust_57550949d7693b36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57550949D7693B36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57550949d7693b36(regime);
                    bencher.iter(|| reference_57550949d7693b36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62CF867B96AD5973.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62cf867b96ad5973(regime);
                    bencher.iter(|| native_62cf867b96ad5973(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62CF867B96AD5973.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62cf867b96ad5973(regime);
                    bencher.iter(|| rust_62cf867b96ad5973(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62CF867B96AD5973.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62cf867b96ad5973(regime);
                    bencher.iter(|| reference_62cf867b96ad5973(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9227449AE5003D7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9227449ae5003d7d(regime);
                    bencher.iter(|| rust_9227449ae5003d7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9227449AE5003D7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9227449ae5003d7d(regime);
                    bencher.iter(|| reference_9227449ae5003d7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17B2E14504374E35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17b2e14504374e35(regime);
                    bencher.iter(|| rust_17b2e14504374e35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17B2E14504374E35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17b2e14504374e35(regime);
                    bencher.iter(|| reference_17b2e14504374e35(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_186908AD877D1273 , REFERENCE_186908AD877D1273 , NATIVE_ED6848C73F5D5ED2 , RUST_ED6848C73F5D5ED2 , REFERENCE_ED6848C73F5D5ED2 , RUST_AECFD155B8DA0566 , REFERENCE_AECFD155B8DA0566 , RUST_BF4A87F664F675CF , REFERENCE_BF4A87F664F675CF , NATIVE_D3AB642EB809D479 , RUST_D3AB642EB809D479 , REFERENCE_D3AB642EB809D479 , RUST_4BCDF4D1F6E8CFB2 , REFERENCE_4BCDF4D1F6E8CFB2 , RUST_4998094F386DD409 , REFERENCE_4998094F386DD409 , RUST_F5874CB49EFF2CB5 , REFERENCE_F5874CB49EFF2CB5 , NATIVE_11F5A6C8D2AAF10C , RUST_11F5A6C8D2AAF10C , REFERENCE_11F5A6C8D2AAF10C , RUST_DB2FB5A8B4D10EF6 , REFERENCE_DB2FB5A8B4D10EF6 , NATIVE_04780AC2B281E526 , RUST_04780AC2B281E526 , REFERENCE_04780AC2B281E526 , NATIVE_08183BD93E979DB1 , RUST_08183BD93E979DB1 , REFERENCE_08183BD93E979DB1 , NATIVE_0E2EE39C1F7B97DC , RUST_0E2EE39C1F7B97DC , REFERENCE_0E2EE39C1F7B97DC , NATIVE_156FC49437E672F4 , RUST_156FC49437E672F4 , REFERENCE_156FC49437E672F4 , NATIVE_3F8F889180C7B114 , RUST_3F8F889180C7B114 , REFERENCE_3F8F889180C7B114 , NATIVE_4A9655A7950546C2 , RUST_4A9655A7950546C2 , REFERENCE_4A9655A7950546C2 , RUST_B1340185DDFEEE13 , REFERENCE_B1340185DDFEEE13 , NATIVE_1F75EDE3EBC7DD8F , RUST_1F75EDE3EBC7DD8F , REFERENCE_1F75EDE3EBC7DD8F , NATIVE_7B4C1C67A0933558 , RUST_7B4C1C67A0933558 , REFERENCE_7B4C1C67A0933558 , NATIVE_2966F2B3B544DE14 , RUST_2966F2B3B544DE14 , REFERENCE_2966F2B3B544DE14 , RUST_37EA5DE2A2B284D0 , REFERENCE_37EA5DE2A2B284D0 , RUST_56D8EB5141D71A24 , REFERENCE_56D8EB5141D71A24 , RUST_7000230B7A61AE94 , REFERENCE_7000230B7A61AE94 , RUST_70161D9E53BCA37A , REFERENCE_70161D9E53BCA37A , RUST_7162FC55C5C39963 , REFERENCE_7162FC55C5C39963 , RUST_A1E9EAFE8442EFF5 , REFERENCE_A1E9EAFE8442EFF5 , RUST_CA6D2B16B914B727 , REFERENCE_CA6D2B16B914B727 , RUST_2F0A81BCC3AA1C79 , REFERENCE_2F0A81BCC3AA1C79 , NATIVE_57550949D7693B36 , RUST_57550949D7693B36 , REFERENCE_57550949D7693B36 , NATIVE_62CF867B96AD5973 , RUST_62CF867B96AD5973 , REFERENCE_62CF867B96AD5973 , RUST_9227449AE5003D7D , REFERENCE_9227449AE5003D7D , RUST_17B2E14504374E35 , REFERENCE_17B2E14504374E35] , } , } ,);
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
