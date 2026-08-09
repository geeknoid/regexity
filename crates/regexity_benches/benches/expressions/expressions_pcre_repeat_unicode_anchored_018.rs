//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_018";
regexity::regex!(Native0, "^gitdir: (.*)$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^gitdir: (.*)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\Aafter:(.*)\\z", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\Aafter:(.*)\\z", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^--version=(.*)$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^--version=(.*)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^/(?<regexp>.*)/(?<flags>[ismU]*)$",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^/(?<regexp>.*)/(?<flags>[ismU]*)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^I should see exactly \"(.*)\" in \"(.*)\"$",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^I should see exactly \"(.*)\" in \"(.*)\"$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^I have a configuration file with \"(.*)\" set to \"(.*)\"$",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^I have a configuration file with \"(.*)\" set to \"(.*)\"$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^I should see date \"(.*)\" in \"(.*)\" unless Windows$",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^I should see date \"(.*)\" in \"(.*)\" unless Windows$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^I should see escaped \"(.*)\" in \"(.*)\"$",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^I should see escaped \"(.*)\" in \"(.*)\"$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^I change \"(.*)\" to contain \"(.*)\"$",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^I change \"(.*)\" to contain \"(.*)\"$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^I should see date \"(.*)\" in \"(.*)\" if on Windows$",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^I should see date \"(.*)\" in \"(.*)\" if on Windows$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^pkg_scripts=\"(.*)\"", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^pkg_scripts=\"(.*)\"", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^# rule:\\[(.*)\\]", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^# rule:\\[(.*)\\]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^I have a configuration file with \"([^\\\"]*)\" set to:$",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^I have a configuration file with \"([^\\\"]*)\" set to:$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^I should see today's time in \"(.*)\"$",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^I should see today's time in \"(.*)\"$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^I should see today's date in \"(.*)\"$",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^I should see today's date in \"(.*)\"$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^I do not have a \"(.*)\" directory$",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^I do not have a \"(.*)\" directory$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^CHECK \\(\\((.*)\\)\\)$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^CHECK \\(\\((.*)\\)\\)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^Table structure for `(.*)`$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^Table structure for `(.*)`$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\A \\$ (.*) \\z", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\A \\$ (.*) \\z", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^Table data for `(.*)`$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^Table data for `(.*)`$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^entity\\.(.*)\\.canonical$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^entity\\.(.*)\\.canonical$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^I delete the file \"(.*)\"$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^I delete the file \"(.*)\"$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\A \\@ (.*) \\z", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\A \\@ (.*) \\z", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^I have a blank site in \"(.*)\"$",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^I have a blank site in \"(.*)\"$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\A \\$[#] (.*) \\z ", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\A \\$[#] (.*) \\z ", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^the \"(.*)\" file should +(not )?exist$",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^the \"(.*)\" file should +(not )?exist$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^the (.*) directory should +(not )?exist$",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^the (.*) directory should +(not )?exist$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^'(.*)'(?:::.*)$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^'(.*)'(?:::.*)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^=head1 (NAME)\\s*", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^=head1 (NAME)\\s*", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\%YAML[: ][\\d\\.]+.*\\z", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\%YAML[: ][\\d\\.]+.*\\z", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^\\+[1-9]\\d{1,14}$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^\\+[1-9]\\d{1,14}$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^on[A-Z]{1}[\\w+]*$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^on[A-Z]{1}[\\w+]*$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12547usize,
        id: "b8b41e21fbb89601",
        pattern: "^gitdir: (.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Git.php",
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
        index: 7203usize,
        id: "c59d4e29142249eb",
        pattern: "\\Aafter:(.*)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 10332usize,
        id: "f0e622a65c60921d",
        pattern: "^--version=(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/bin/php-parse",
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
        index: 10423usize,
        id: "3d244bf492b3a273",
        pattern: "^/(?<regexp>.*)/(?<flags>[ismU]*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/untrusted_regexp/ruby_syntax.rb",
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
        index: 10774usize,
        id: "319d0f23075d82c7",
        pattern: "^I should see exactly \"(.*)\" in \"(.*)\"$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10748usize,
        id: "628d64a6715f1a90",
        pattern: "^I have a configuration file with \"(.*)\" set to \"(.*)\"$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10772usize,
        id: "77d57acb97350558",
        pattern: "^I should see date \"(.*)\" in \"(.*)\" unless Windows$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10773usize,
        id: "7ddfbe1823321122",
        pattern: "^I should see escaped \"(.*)\" in \"(.*)\"$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10744usize,
        id: "9376670dbcfa5595",
        pattern: "^I change \"(.*)\" to contain \"(.*)\"$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10771usize,
        id: "9fcbc69274521044",
        pattern: "^I should see date \"(.*)\" in \"(.*)\" if on Windows$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 12789usize,
        id: "2510f140b4d9596c",
        pattern: "^pkg_scripts=\"(.*)\"",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/provider/service/openbsd.rb",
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
        index: 8649usize,
        id: "e4bd1213acbb5127",
        pattern: "^# rule:\\[(.*)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve_script.php",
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
        index: 10749usize,
        id: "0884c7047145ba89",
        pattern: "^I have a configuration file with \"([^\\\"]*)\" set to:$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10776usize,
        id: "0c7643ec9920f1e4",
        pattern: "^I should see today's time in \"(.*)\"$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10775usize,
        id: "31942617f9c2aad7",
        pattern: "^I should see today's date in \"(.*)\"$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10746usize,
        id: "3f28b53e7e388f6f",
        pattern: "^I do not have a \"(.*)\" directory$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10687usize,
        id: "741eb5ba6650e41a",
        pattern: "^CHECK \\(\\((.*)\\)\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/Schema/PostgresSchemaDialect.php",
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
        index: 10860usize,
        id: "85eb6d315273c4ea",
        pattern: "^Table structure for `(.*)`$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Plugins/Import/ImportMediawiki.php",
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
        index: 6956usize,
        id: "89be4f5020806615",
        pattern: "\\A \\$ (.*) \\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Variables/RequireNegativeIndices.pm",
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
        index: 10859usize,
        id: "8a8b9a9e009e0ae5",
        pattern: "^Table data for `(.*)`$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Plugins/Import/ImportMediawiki.php",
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
        index: 12488usize,
        id: "8d177f930127443f",
        pattern: "^entity\\.(.*)\\.canonical$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/migrate/src/Plugin/migrate/process/LinkUri.php",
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
        index: 10745usize,
        id: "9154999e67c32ded",
        pattern: "^I delete the file \"(.*)\"$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 6959usize,
        id: "fe82730a648245e9",
        pattern: "\\A \\@ (.*) \\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Variables/RequireNegativeIndices.pm",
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
        index: 10747usize,
        id: "ff2513734cdf93be",
        pattern: "^I have a blank site in \"(.*)\"$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 6957usize,
        id: "cf851489366f1b10",
        pattern: "\\A \\$[#] (.*) \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Variables/RequireNegativeIndices.pm",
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
        index: 12877usize,
        id: "bbfb957005345b19",
        pattern: "^the \"(.*)\" file should +(not )?exist$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 12878usize,
        id: "d5f0b6b97e54beb0",
        pattern: "^the (.*) directory should +(not )?exist$",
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
        index: 8718usize,
        id: "30c257b5e9423306",
        pattern: "^'(.*)'(?:::.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/Schema/PostgresSchemaDialect.php",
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
        index: 10612usize,
        id: "c586468a4d48195e",
        pattern: "^=head1 (NAME)\\s*",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/pod/buildtoc",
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
        index: 11721usize,
        id: "d411f27dab02c3b8",
        pattern: "^\\%YAML[: ][\\d\\.]+.*\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
        index: 11768usize,
        id: "df0d1ee52fc50267",
        pattern: "^\\+[1-9]\\d{1,14}$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Notifier/Bridge/ClickSend/ClickSendTransport.php",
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
        index: 12751usize,
        id: "73f8076a85784009",
        pattern: "^on[A-Z]{1}[\\w+]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/twig/DebugExtension.php",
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
    fn setup_native_b8b41e21fbb89601(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8B41E21FBB89601,
        GROUP_NAME,
        "count_pcre_gitdir_b8b41e21fbb89601"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8b41e21fbb89601)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8b41e21fbb89601)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8b41e21fbb89601)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8b41e21fbb89601)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8b41e21fbb89601)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8b41e21fbb89601)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8b41e21fbb89601)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8b41e21fbb89601)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8b41e21fbb89601)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8b41e21fbb89601)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8b41e21fbb89601)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8b41e21fbb89601)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8b41e21fbb89601)]
    fn native_b8b41e21fbb89601(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8b41e21fbb89601"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8b41e21fbb89601(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8B41E21FBB89601,
        GROUP_NAME,
        "count_rust_gitdir_b8b41e21fbb89601"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8b41e21fbb89601)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8b41e21fbb89601)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8b41e21fbb89601)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8b41e21fbb89601)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8b41e21fbb89601)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8b41e21fbb89601)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8b41e21fbb89601)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8b41e21fbb89601)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8b41e21fbb89601)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8b41e21fbb89601)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8b41e21fbb89601)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8b41e21fbb89601)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8b41e21fbb89601)]
    fn rust_b8b41e21fbb89601(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8b41e21fbb89601"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8b41e21fbb89601(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8B41E21FBB89601,
        GROUP_NAME,
        "count_rust_gitdir_b8b41e21fbb89601"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8b41e21fbb89601)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8b41e21fbb89601)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8b41e21fbb89601)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8b41e21fbb89601)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8b41e21fbb89601)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8b41e21fbb89601)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8b41e21fbb89601)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8b41e21fbb89601)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8b41e21fbb89601)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8b41e21fbb89601)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8b41e21fbb89601)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8b41e21fbb89601)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8b41e21fbb89601)]
    fn reference_b8b41e21fbb89601(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8b41e21fbb89601"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c59d4e29142249eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C59D4E29142249EB,
        GROUP_NAME,
        "count_rust_aafter_z_c59d4e29142249eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c59d4e29142249eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c59d4e29142249eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c59d4e29142249eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c59d4e29142249eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c59d4e29142249eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c59d4e29142249eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c59d4e29142249eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c59d4e29142249eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c59d4e29142249eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c59d4e29142249eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c59d4e29142249eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c59d4e29142249eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c59d4e29142249eb)]
    fn rust_c59d4e29142249eb(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c59d4e29142249eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c59d4e29142249eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C59D4E29142249EB,
        GROUP_NAME,
        "count_rust_aafter_z_c59d4e29142249eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c59d4e29142249eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c59d4e29142249eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c59d4e29142249eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c59d4e29142249eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c59d4e29142249eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c59d4e29142249eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c59d4e29142249eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c59d4e29142249eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c59d4e29142249eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c59d4e29142249eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c59d4e29142249eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c59d4e29142249eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c59d4e29142249eb)]
    fn reference_c59d4e29142249eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c59d4e29142249eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0e622a65c60921d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0E622A65C60921D,
        GROUP_NAME,
        "count_pcre_version_f0e622a65c60921d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0e622a65c60921d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0e622a65c60921d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0e622a65c60921d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0e622a65c60921d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0e622a65c60921d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0e622a65c60921d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0e622a65c60921d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0e622a65c60921d)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0e622a65c60921d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0e622a65c60921d)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0e622a65c60921d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0e622a65c60921d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0e622a65c60921d)]
    fn native_f0e622a65c60921d(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0e622a65c60921d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0e622a65c60921d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0E622A65C60921D,
        GROUP_NAME,
        "count_rust_version_f0e622a65c60921d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0e622a65c60921d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0e622a65c60921d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0e622a65c60921d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0e622a65c60921d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0e622a65c60921d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0e622a65c60921d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0e622a65c60921d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0e622a65c60921d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0e622a65c60921d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0e622a65c60921d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0e622a65c60921d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0e622a65c60921d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0e622a65c60921d)]
    fn rust_f0e622a65c60921d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0e622a65c60921d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0e622a65c60921d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0E622A65C60921D,
        GROUP_NAME,
        "count_rust_version_f0e622a65c60921d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0e622a65c60921d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0e622a65c60921d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0e622a65c60921d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0e622a65c60921d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0e622a65c60921d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0e622a65c60921d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0e622a65c60921d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0e622a65c60921d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0e622a65c60921d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0e622a65c60921d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0e622a65c60921d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0e622a65c60921d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0e622a65c60921d)]
    fn reference_f0e622a65c60921d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0e622a65c60921d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d244bf492b3a273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D244BF492B3A273,
        GROUP_NAME,
        "count_pcre_regexp_flags_ismu_3d244bf492b3a273"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d244bf492b3a273)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d244bf492b3a273)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d244bf492b3a273)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d244bf492b3a273)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d244bf492b3a273)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d244bf492b3a273)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d244bf492b3a273)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d244bf492b3a273)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d244bf492b3a273)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d244bf492b3a273)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d244bf492b3a273)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d244bf492b3a273)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d244bf492b3a273)]
    fn native_3d244bf492b3a273(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d244bf492b3a273"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d244bf492b3a273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D244BF492B3A273,
        GROUP_NAME,
        "count_rust_regexp_flags_ismu_3d244bf492b3a273"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d244bf492b3a273)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d244bf492b3a273)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d244bf492b3a273)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d244bf492b3a273)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d244bf492b3a273)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d244bf492b3a273)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d244bf492b3a273)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d244bf492b3a273)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d244bf492b3a273)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d244bf492b3a273)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d244bf492b3a273)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d244bf492b3a273)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d244bf492b3a273)]
    fn rust_3d244bf492b3a273(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d244bf492b3a273"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d244bf492b3a273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D244BF492B3A273,
        GROUP_NAME,
        "count_rust_regexp_flags_ismu_3d244bf492b3a273"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d244bf492b3a273)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d244bf492b3a273)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d244bf492b3a273)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d244bf492b3a273)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d244bf492b3a273)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d244bf492b3a273)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d244bf492b3a273)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d244bf492b3a273)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d244bf492b3a273)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d244bf492b3a273)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d244bf492b3a273)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d244bf492b3a273)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d244bf492b3a273)]
    fn reference_3d244bf492b3a273(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d244bf492b3a273"
        );
        std::hint::black_box(result)
    }
    fn setup_native_319d0f23075d82c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_319D0F23075D82C7,
        GROUP_NAME,
        "count_pcre_i_should_see_exactly_319d0f23075d82c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_319d0f23075d82c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_319d0f23075d82c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_319d0f23075d82c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_319d0f23075d82c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_319d0f23075d82c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_319d0f23075d82c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_319d0f23075d82c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_319d0f23075d82c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_319d0f23075d82c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_319d0f23075d82c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_319d0f23075d82c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_319d0f23075d82c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_319d0f23075d82c7)]
    fn native_319d0f23075d82c7(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_319d0f23075d82c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_319d0f23075d82c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_319D0F23075D82C7,
        GROUP_NAME,
        "count_rust_i_should_see_exactly_319d0f23075d82c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_319d0f23075d82c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_319d0f23075d82c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_319d0f23075d82c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_319d0f23075d82c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_319d0f23075d82c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_319d0f23075d82c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_319d0f23075d82c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_319d0f23075d82c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_319d0f23075d82c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_319d0f23075d82c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_319d0f23075d82c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_319d0f23075d82c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_319d0f23075d82c7)]
    fn rust_319d0f23075d82c7(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_319d0f23075d82c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_319d0f23075d82c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_319D0F23075D82C7,
        GROUP_NAME,
        "count_rust_i_should_see_exactly_319d0f23075d82c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_319d0f23075d82c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_319d0f23075d82c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_319d0f23075d82c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_319d0f23075d82c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_319d0f23075d82c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_319d0f23075d82c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_319d0f23075d82c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_319d0f23075d82c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_319d0f23075d82c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_319d0f23075d82c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_319d0f23075d82c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_319d0f23075d82c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_319d0f23075d82c7)]
    fn reference_319d0f23075d82c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_319d0f23075d82c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_628d64a6715f1a90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_628D64A6715F1A90,
        GROUP_NAME,
        "count_pcre_i_have_a_configuration_628d64a6715f1a90"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_628d64a6715f1a90)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_628d64a6715f1a90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_628d64a6715f1a90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_628d64a6715f1a90)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_628d64a6715f1a90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_628d64a6715f1a90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_628d64a6715f1a90)]
    #[bench::zero_run(args = (7usize), setup = setup_native_628d64a6715f1a90)]
    #[bench::space_run(args = (8usize), setup = setup_native_628d64a6715f1a90)]
    #[bench::newline_run(args = (9usize), setup = setup_native_628d64a6715f1a90)]
    #[bench::alternating(args = (10usize), setup = setup_native_628d64a6715f1a90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_628d64a6715f1a90)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_628d64a6715f1a90)]
    fn native_628d64a6715f1a90(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_628d64a6715f1a90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_628d64a6715f1a90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_628D64A6715F1A90,
        GROUP_NAME,
        "count_rust_i_have_a_configuration_628d64a6715f1a90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_628d64a6715f1a90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_628d64a6715f1a90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_628d64a6715f1a90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_628d64a6715f1a90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_628d64a6715f1a90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_628d64a6715f1a90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_628d64a6715f1a90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_628d64a6715f1a90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_628d64a6715f1a90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_628d64a6715f1a90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_628d64a6715f1a90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_628d64a6715f1a90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_628d64a6715f1a90)]
    fn rust_628d64a6715f1a90(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_628d64a6715f1a90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_628d64a6715f1a90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_628D64A6715F1A90,
        GROUP_NAME,
        "count_rust_i_have_a_configuration_628d64a6715f1a90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_628d64a6715f1a90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_628d64a6715f1a90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_628d64a6715f1a90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_628d64a6715f1a90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_628d64a6715f1a90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_628d64a6715f1a90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_628d64a6715f1a90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_628d64a6715f1a90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_628d64a6715f1a90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_628d64a6715f1a90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_628d64a6715f1a90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_628d64a6715f1a90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_628d64a6715f1a90)]
    fn reference_628d64a6715f1a90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_628d64a6715f1a90"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77d57acb97350558(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77D57ACB97350558,
        GROUP_NAME,
        "count_pcre_i_should_see_date_77d57acb97350558"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77d57acb97350558)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77d57acb97350558)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77d57acb97350558)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77d57acb97350558)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77d57acb97350558)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77d57acb97350558)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77d57acb97350558)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77d57acb97350558)]
    #[bench::space_run(args = (8usize), setup = setup_native_77d57acb97350558)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77d57acb97350558)]
    #[bench::alternating(args = (10usize), setup = setup_native_77d57acb97350558)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77d57acb97350558)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77d57acb97350558)]
    fn native_77d57acb97350558(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77d57acb97350558"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77d57acb97350558(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77D57ACB97350558,
        GROUP_NAME,
        "count_rust_i_should_see_date_77d57acb97350558"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77d57acb97350558)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77d57acb97350558)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77d57acb97350558)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77d57acb97350558)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77d57acb97350558)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77d57acb97350558)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77d57acb97350558)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77d57acb97350558)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77d57acb97350558)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77d57acb97350558)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77d57acb97350558)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77d57acb97350558)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77d57acb97350558)]
    fn rust_77d57acb97350558(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77d57acb97350558"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77d57acb97350558(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77D57ACB97350558,
        GROUP_NAME,
        "count_rust_i_should_see_date_77d57acb97350558"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77d57acb97350558)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77d57acb97350558)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77d57acb97350558)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77d57acb97350558)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77d57acb97350558)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77d57acb97350558)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77d57acb97350558)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77d57acb97350558)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77d57acb97350558)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77d57acb97350558)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77d57acb97350558)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77d57acb97350558)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77d57acb97350558)]
    fn reference_77d57acb97350558(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77d57acb97350558"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ddfbe1823321122(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7DDFBE1823321122,
        GROUP_NAME,
        "count_pcre_i_should_see_escaped_7ddfbe1823321122"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ddfbe1823321122)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ddfbe1823321122)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ddfbe1823321122)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ddfbe1823321122)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ddfbe1823321122)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ddfbe1823321122)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ddfbe1823321122)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ddfbe1823321122)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ddfbe1823321122)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ddfbe1823321122)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ddfbe1823321122)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ddfbe1823321122)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ddfbe1823321122)]
    fn native_7ddfbe1823321122(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ddfbe1823321122"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ddfbe1823321122(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DDFBE1823321122,
        GROUP_NAME,
        "count_rust_i_should_see_escaped_7ddfbe1823321122"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ddfbe1823321122)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ddfbe1823321122)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ddfbe1823321122)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ddfbe1823321122)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ddfbe1823321122)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ddfbe1823321122)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ddfbe1823321122)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ddfbe1823321122)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ddfbe1823321122)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ddfbe1823321122)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ddfbe1823321122)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ddfbe1823321122)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ddfbe1823321122)]
    fn rust_7ddfbe1823321122(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ddfbe1823321122"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ddfbe1823321122(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DDFBE1823321122,
        GROUP_NAME,
        "count_rust_i_should_see_escaped_7ddfbe1823321122"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ddfbe1823321122)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ddfbe1823321122)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ddfbe1823321122)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ddfbe1823321122)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ddfbe1823321122)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ddfbe1823321122)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ddfbe1823321122)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ddfbe1823321122)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ddfbe1823321122)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ddfbe1823321122)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ddfbe1823321122)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ddfbe1823321122)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ddfbe1823321122)]
    fn reference_7ddfbe1823321122(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ddfbe1823321122"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9376670dbcfa5595(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9376670DBCFA5595,
        GROUP_NAME,
        "count_pcre_i_change_to_contain_9376670dbcfa5595"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9376670dbcfa5595)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9376670dbcfa5595)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9376670dbcfa5595)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9376670dbcfa5595)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9376670dbcfa5595)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9376670dbcfa5595)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9376670dbcfa5595)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9376670dbcfa5595)]
    #[bench::space_run(args = (8usize), setup = setup_native_9376670dbcfa5595)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9376670dbcfa5595)]
    #[bench::alternating(args = (10usize), setup = setup_native_9376670dbcfa5595)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9376670dbcfa5595)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9376670dbcfa5595)]
    fn native_9376670dbcfa5595(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9376670dbcfa5595"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9376670dbcfa5595(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9376670DBCFA5595,
        GROUP_NAME,
        "count_rust_i_change_to_contain_9376670dbcfa5595"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9376670dbcfa5595)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9376670dbcfa5595)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9376670dbcfa5595)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9376670dbcfa5595)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9376670dbcfa5595)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9376670dbcfa5595)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9376670dbcfa5595)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9376670dbcfa5595)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9376670dbcfa5595)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9376670dbcfa5595)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9376670dbcfa5595)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9376670dbcfa5595)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9376670dbcfa5595)]
    fn rust_9376670dbcfa5595(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9376670dbcfa5595"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9376670dbcfa5595(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9376670DBCFA5595,
        GROUP_NAME,
        "count_rust_i_change_to_contain_9376670dbcfa5595"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9376670dbcfa5595)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9376670dbcfa5595)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9376670dbcfa5595)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9376670dbcfa5595)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9376670dbcfa5595)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9376670dbcfa5595)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9376670dbcfa5595)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9376670dbcfa5595)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9376670dbcfa5595)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9376670dbcfa5595)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9376670dbcfa5595)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9376670dbcfa5595)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9376670dbcfa5595)]
    fn reference_9376670dbcfa5595(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9376670dbcfa5595"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9fcbc69274521044(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9FCBC69274521044,
        GROUP_NAME,
        "count_pcre_i_should_see_date_9fcbc69274521044"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9fcbc69274521044)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9fcbc69274521044)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9fcbc69274521044)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9fcbc69274521044)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9fcbc69274521044)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9fcbc69274521044)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9fcbc69274521044)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9fcbc69274521044)]
    #[bench::space_run(args = (8usize), setup = setup_native_9fcbc69274521044)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9fcbc69274521044)]
    #[bench::alternating(args = (10usize), setup = setup_native_9fcbc69274521044)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9fcbc69274521044)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9fcbc69274521044)]
    fn native_9fcbc69274521044(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9fcbc69274521044"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9fcbc69274521044(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FCBC69274521044,
        GROUP_NAME,
        "count_rust_i_should_see_date_9fcbc69274521044"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9fcbc69274521044)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9fcbc69274521044)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9fcbc69274521044)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9fcbc69274521044)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9fcbc69274521044)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9fcbc69274521044)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9fcbc69274521044)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9fcbc69274521044)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9fcbc69274521044)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9fcbc69274521044)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9fcbc69274521044)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9fcbc69274521044)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9fcbc69274521044)]
    fn rust_9fcbc69274521044(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9fcbc69274521044"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fcbc69274521044(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FCBC69274521044,
        GROUP_NAME,
        "count_rust_i_should_see_date_9fcbc69274521044"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fcbc69274521044)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fcbc69274521044)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fcbc69274521044)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fcbc69274521044)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fcbc69274521044)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fcbc69274521044)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fcbc69274521044)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fcbc69274521044)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fcbc69274521044)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fcbc69274521044)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fcbc69274521044)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fcbc69274521044)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fcbc69274521044)]
    fn reference_9fcbc69274521044(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fcbc69274521044"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2510f140b4d9596c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2510F140B4D9596C,
        GROUP_NAME,
        "count_pcre_pkg_scripts_2510f140b4d9596c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2510f140b4d9596c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2510f140b4d9596c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2510f140b4d9596c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2510f140b4d9596c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2510f140b4d9596c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2510f140b4d9596c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2510f140b4d9596c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2510f140b4d9596c)]
    #[bench::space_run(args = (8usize), setup = setup_native_2510f140b4d9596c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2510f140b4d9596c)]
    #[bench::alternating(args = (10usize), setup = setup_native_2510f140b4d9596c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2510f140b4d9596c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2510f140b4d9596c)]
    fn native_2510f140b4d9596c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2510f140b4d9596c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2510f140b4d9596c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2510F140B4D9596C,
        GROUP_NAME,
        "count_rust_pkg_scripts_2510f140b4d9596c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2510f140b4d9596c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2510f140b4d9596c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2510f140b4d9596c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2510f140b4d9596c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2510f140b4d9596c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2510f140b4d9596c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2510f140b4d9596c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2510f140b4d9596c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2510f140b4d9596c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2510f140b4d9596c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2510f140b4d9596c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2510f140b4d9596c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2510f140b4d9596c)]
    fn rust_2510f140b4d9596c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2510f140b4d9596c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2510f140b4d9596c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2510F140B4D9596C,
        GROUP_NAME,
        "count_rust_pkg_scripts_2510f140b4d9596c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2510f140b4d9596c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2510f140b4d9596c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2510f140b4d9596c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2510f140b4d9596c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2510f140b4d9596c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2510f140b4d9596c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2510f140b4d9596c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2510f140b4d9596c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2510f140b4d9596c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2510f140b4d9596c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2510f140b4d9596c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2510f140b4d9596c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2510f140b4d9596c)]
    fn reference_2510f140b4d9596c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2510f140b4d9596c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4bd1213acbb5127(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4BD1213ACBB5127,
        GROUP_NAME,
        "count_pcre_rule_e4bd1213acbb5127"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4bd1213acbb5127)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4bd1213acbb5127)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4bd1213acbb5127)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4bd1213acbb5127)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4bd1213acbb5127)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4bd1213acbb5127)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4bd1213acbb5127)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4bd1213acbb5127)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4bd1213acbb5127)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4bd1213acbb5127)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4bd1213acbb5127)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4bd1213acbb5127)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4bd1213acbb5127)]
    fn native_e4bd1213acbb5127(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4bd1213acbb5127"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4bd1213acbb5127(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E4BD1213ACBB5127, GROUP_NAME, "count_rust_rule_e4bd1213acbb5127")]
    #[bench::empty(args = (0usize), setup = setup_rust_e4bd1213acbb5127)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4bd1213acbb5127)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4bd1213acbb5127)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4bd1213acbb5127)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4bd1213acbb5127)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4bd1213acbb5127)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4bd1213acbb5127)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4bd1213acbb5127)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4bd1213acbb5127)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4bd1213acbb5127)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4bd1213acbb5127)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4bd1213acbb5127)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4bd1213acbb5127)]
    fn rust_e4bd1213acbb5127(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4bd1213acbb5127"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4bd1213acbb5127(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4BD1213ACBB5127,
        GROUP_NAME,
        "count_rust_rule_e4bd1213acbb5127"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4bd1213acbb5127)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4bd1213acbb5127)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4bd1213acbb5127)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4bd1213acbb5127)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4bd1213acbb5127)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4bd1213acbb5127)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4bd1213acbb5127)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4bd1213acbb5127)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4bd1213acbb5127)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4bd1213acbb5127)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4bd1213acbb5127)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4bd1213acbb5127)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4bd1213acbb5127)]
    fn reference_e4bd1213acbb5127(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4bd1213acbb5127"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0884c7047145ba89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0884C7047145BA89,
        GROUP_NAME,
        "count_pcre_i_have_a_configuration_0884c7047145ba89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0884c7047145ba89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0884c7047145ba89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0884c7047145ba89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0884c7047145ba89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0884c7047145ba89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0884c7047145ba89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0884c7047145ba89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0884c7047145ba89)]
    #[bench::space_run(args = (8usize), setup = setup_native_0884c7047145ba89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0884c7047145ba89)]
    #[bench::alternating(args = (10usize), setup = setup_native_0884c7047145ba89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0884c7047145ba89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0884c7047145ba89)]
    fn native_0884c7047145ba89(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0884c7047145ba89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0884c7047145ba89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0884C7047145BA89,
        GROUP_NAME,
        "count_rust_i_have_a_configuration_0884c7047145ba89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0884c7047145ba89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0884c7047145ba89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0884c7047145ba89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0884c7047145ba89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0884c7047145ba89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0884c7047145ba89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0884c7047145ba89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0884c7047145ba89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0884c7047145ba89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0884c7047145ba89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0884c7047145ba89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0884c7047145ba89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0884c7047145ba89)]
    fn rust_0884c7047145ba89(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0884c7047145ba89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0884c7047145ba89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0884C7047145BA89,
        GROUP_NAME,
        "count_rust_i_have_a_configuration_0884c7047145ba89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0884c7047145ba89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0884c7047145ba89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0884c7047145ba89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0884c7047145ba89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0884c7047145ba89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0884c7047145ba89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0884c7047145ba89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0884c7047145ba89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0884c7047145ba89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0884c7047145ba89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0884c7047145ba89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0884c7047145ba89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0884c7047145ba89)]
    fn reference_0884c7047145ba89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0884c7047145ba89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c7643ec9920f1e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C7643EC9920F1E4,
        GROUP_NAME,
        "count_pcre_i_should_see_today_0c7643ec9920f1e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c7643ec9920f1e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c7643ec9920f1e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c7643ec9920f1e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c7643ec9920f1e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c7643ec9920f1e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c7643ec9920f1e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c7643ec9920f1e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c7643ec9920f1e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c7643ec9920f1e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c7643ec9920f1e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c7643ec9920f1e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c7643ec9920f1e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c7643ec9920f1e4)]
    fn native_0c7643ec9920f1e4(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c7643ec9920f1e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c7643ec9920f1e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C7643EC9920F1E4,
        GROUP_NAME,
        "count_rust_i_should_see_today_0c7643ec9920f1e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c7643ec9920f1e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c7643ec9920f1e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c7643ec9920f1e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c7643ec9920f1e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c7643ec9920f1e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c7643ec9920f1e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c7643ec9920f1e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c7643ec9920f1e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c7643ec9920f1e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c7643ec9920f1e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c7643ec9920f1e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c7643ec9920f1e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c7643ec9920f1e4)]
    fn rust_0c7643ec9920f1e4(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c7643ec9920f1e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c7643ec9920f1e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C7643EC9920F1E4,
        GROUP_NAME,
        "count_rust_i_should_see_today_0c7643ec9920f1e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c7643ec9920f1e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c7643ec9920f1e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c7643ec9920f1e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c7643ec9920f1e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c7643ec9920f1e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c7643ec9920f1e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c7643ec9920f1e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c7643ec9920f1e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c7643ec9920f1e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c7643ec9920f1e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c7643ec9920f1e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c7643ec9920f1e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c7643ec9920f1e4)]
    fn reference_0c7643ec9920f1e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c7643ec9920f1e4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31942617f9c2aad7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31942617F9C2AAD7,
        GROUP_NAME,
        "count_pcre_i_should_see_today_31942617f9c2aad7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31942617f9c2aad7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31942617f9c2aad7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31942617f9c2aad7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31942617f9c2aad7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31942617f9c2aad7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31942617f9c2aad7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31942617f9c2aad7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31942617f9c2aad7)]
    #[bench::space_run(args = (8usize), setup = setup_native_31942617f9c2aad7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31942617f9c2aad7)]
    #[bench::alternating(args = (10usize), setup = setup_native_31942617f9c2aad7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31942617f9c2aad7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31942617f9c2aad7)]
    fn native_31942617f9c2aad7(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31942617f9c2aad7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31942617f9c2aad7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31942617F9C2AAD7,
        GROUP_NAME,
        "count_rust_i_should_see_today_31942617f9c2aad7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31942617f9c2aad7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31942617f9c2aad7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31942617f9c2aad7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31942617f9c2aad7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31942617f9c2aad7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31942617f9c2aad7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31942617f9c2aad7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31942617f9c2aad7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31942617f9c2aad7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31942617f9c2aad7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31942617f9c2aad7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31942617f9c2aad7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31942617f9c2aad7)]
    fn rust_31942617f9c2aad7(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31942617f9c2aad7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31942617f9c2aad7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31942617F9C2AAD7,
        GROUP_NAME,
        "count_rust_i_should_see_today_31942617f9c2aad7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31942617f9c2aad7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31942617f9c2aad7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31942617f9c2aad7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31942617f9c2aad7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31942617f9c2aad7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31942617f9c2aad7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31942617f9c2aad7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31942617f9c2aad7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31942617f9c2aad7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31942617f9c2aad7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31942617f9c2aad7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31942617f9c2aad7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31942617f9c2aad7)]
    fn reference_31942617f9c2aad7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31942617f9c2aad7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f28b53e7e388f6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F28B53E7E388F6F,
        GROUP_NAME,
        "count_pcre_i_do_not_have_3f28b53e7e388f6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f28b53e7e388f6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f28b53e7e388f6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f28b53e7e388f6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f28b53e7e388f6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f28b53e7e388f6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f28b53e7e388f6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f28b53e7e388f6f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f28b53e7e388f6f)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f28b53e7e388f6f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f28b53e7e388f6f)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f28b53e7e388f6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f28b53e7e388f6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f28b53e7e388f6f)]
    fn native_3f28b53e7e388f6f(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f28b53e7e388f6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f28b53e7e388f6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F28B53E7E388F6F,
        GROUP_NAME,
        "count_rust_i_do_not_have_3f28b53e7e388f6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f28b53e7e388f6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f28b53e7e388f6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f28b53e7e388f6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f28b53e7e388f6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f28b53e7e388f6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f28b53e7e388f6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f28b53e7e388f6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f28b53e7e388f6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f28b53e7e388f6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f28b53e7e388f6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f28b53e7e388f6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f28b53e7e388f6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f28b53e7e388f6f)]
    fn rust_3f28b53e7e388f6f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f28b53e7e388f6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f28b53e7e388f6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F28B53E7E388F6F,
        GROUP_NAME,
        "count_rust_i_do_not_have_3f28b53e7e388f6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f28b53e7e388f6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f28b53e7e388f6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f28b53e7e388f6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f28b53e7e388f6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f28b53e7e388f6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f28b53e7e388f6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f28b53e7e388f6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f28b53e7e388f6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f28b53e7e388f6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f28b53e7e388f6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f28b53e7e388f6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f28b53e7e388f6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f28b53e7e388f6f)]
    fn reference_3f28b53e7e388f6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f28b53e7e388f6f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_741eb5ba6650e41a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_741EB5BA6650E41A,
        GROUP_NAME,
        "count_pcre_check_741eb5ba6650e41a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_741eb5ba6650e41a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_741eb5ba6650e41a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_741eb5ba6650e41a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_741eb5ba6650e41a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_741eb5ba6650e41a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_741eb5ba6650e41a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_741eb5ba6650e41a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_741eb5ba6650e41a)]
    #[bench::space_run(args = (8usize), setup = setup_native_741eb5ba6650e41a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_741eb5ba6650e41a)]
    #[bench::alternating(args = (10usize), setup = setup_native_741eb5ba6650e41a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_741eb5ba6650e41a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_741eb5ba6650e41a)]
    fn native_741eb5ba6650e41a(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_741eb5ba6650e41a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_741eb5ba6650e41a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_741EB5BA6650E41A, GROUP_NAME, "count_rust_check_741eb5ba6650e41a")]
    #[bench::empty(args = (0usize), setup = setup_rust_741eb5ba6650e41a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_741eb5ba6650e41a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_741eb5ba6650e41a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_741eb5ba6650e41a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_741eb5ba6650e41a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_741eb5ba6650e41a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_741eb5ba6650e41a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_741eb5ba6650e41a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_741eb5ba6650e41a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_741eb5ba6650e41a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_741eb5ba6650e41a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_741eb5ba6650e41a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_741eb5ba6650e41a)]
    fn rust_741eb5ba6650e41a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_741eb5ba6650e41a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_741eb5ba6650e41a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_741EB5BA6650E41A,
        GROUP_NAME,
        "count_rust_check_741eb5ba6650e41a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_741eb5ba6650e41a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_741eb5ba6650e41a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_741eb5ba6650e41a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_741eb5ba6650e41a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_741eb5ba6650e41a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_741eb5ba6650e41a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_741eb5ba6650e41a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_741eb5ba6650e41a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_741eb5ba6650e41a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_741eb5ba6650e41a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_741eb5ba6650e41a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_741eb5ba6650e41a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_741eb5ba6650e41a)]
    fn reference_741eb5ba6650e41a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_741eb5ba6650e41a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_85eb6d315273c4ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_85EB6D315273C4EA,
        GROUP_NAME,
        "count_pcre_table_structure_for_85eb6d315273c4ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_85eb6d315273c4ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_85eb6d315273c4ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_85eb6d315273c4ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_85eb6d315273c4ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_85eb6d315273c4ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_85eb6d315273c4ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_85eb6d315273c4ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_85eb6d315273c4ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_85eb6d315273c4ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_85eb6d315273c4ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_85eb6d315273c4ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_85eb6d315273c4ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_85eb6d315273c4ea)]
    fn native_85eb6d315273c4ea(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_85eb6d315273c4ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85eb6d315273c4ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85EB6D315273C4EA,
        GROUP_NAME,
        "count_rust_table_structure_for_85eb6d315273c4ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85eb6d315273c4ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85eb6d315273c4ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85eb6d315273c4ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85eb6d315273c4ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85eb6d315273c4ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85eb6d315273c4ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85eb6d315273c4ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85eb6d315273c4ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85eb6d315273c4ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85eb6d315273c4ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85eb6d315273c4ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85eb6d315273c4ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85eb6d315273c4ea)]
    fn rust_85eb6d315273c4ea(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85eb6d315273c4ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85eb6d315273c4ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85EB6D315273C4EA,
        GROUP_NAME,
        "count_rust_table_structure_for_85eb6d315273c4ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85eb6d315273c4ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85eb6d315273c4ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85eb6d315273c4ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85eb6d315273c4ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85eb6d315273c4ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85eb6d315273c4ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85eb6d315273c4ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85eb6d315273c4ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85eb6d315273c4ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85eb6d315273c4ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85eb6d315273c4ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85eb6d315273c4ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85eb6d315273c4ea)]
    fn reference_85eb6d315273c4ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85eb6d315273c4ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89be4f5020806615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_89BE4F5020806615, GROUP_NAME, "count_pcre_a_z_89be4f5020806615")]
    #[bench::empty(args = (0usize), setup = setup_native_89be4f5020806615)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89be4f5020806615)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89be4f5020806615)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89be4f5020806615)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89be4f5020806615)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89be4f5020806615)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89be4f5020806615)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89be4f5020806615)]
    #[bench::space_run(args = (8usize), setup = setup_native_89be4f5020806615)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89be4f5020806615)]
    #[bench::alternating(args = (10usize), setup = setup_native_89be4f5020806615)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89be4f5020806615)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89be4f5020806615)]
    fn native_89be4f5020806615(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89be4f5020806615"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89be4f5020806615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_89BE4F5020806615, GROUP_NAME, "count_rust_a_z_89be4f5020806615")]
    #[bench::empty(args = (0usize), setup = setup_rust_89be4f5020806615)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89be4f5020806615)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89be4f5020806615)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89be4f5020806615)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89be4f5020806615)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89be4f5020806615)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89be4f5020806615)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89be4f5020806615)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89be4f5020806615)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89be4f5020806615)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89be4f5020806615)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89be4f5020806615)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89be4f5020806615)]
    fn rust_89be4f5020806615(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89be4f5020806615"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89be4f5020806615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89BE4F5020806615,
        GROUP_NAME,
        "count_rust_a_z_89be4f5020806615"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89be4f5020806615)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89be4f5020806615)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89be4f5020806615)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89be4f5020806615)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89be4f5020806615)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89be4f5020806615)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89be4f5020806615)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89be4f5020806615)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89be4f5020806615)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89be4f5020806615)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89be4f5020806615)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89be4f5020806615)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89be4f5020806615)]
    fn reference_89be4f5020806615(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89be4f5020806615"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a8b9a9e009e0ae5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A8B9A9E009E0AE5,
        GROUP_NAME,
        "count_pcre_table_data_for_8a8b9a9e009e0ae5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a8b9a9e009e0ae5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a8b9a9e009e0ae5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a8b9a9e009e0ae5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a8b9a9e009e0ae5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a8b9a9e009e0ae5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a8b9a9e009e0ae5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a8b9a9e009e0ae5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a8b9a9e009e0ae5)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a8b9a9e009e0ae5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a8b9a9e009e0ae5)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a8b9a9e009e0ae5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a8b9a9e009e0ae5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a8b9a9e009e0ae5)]
    fn native_8a8b9a9e009e0ae5(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a8b9a9e009e0ae5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a8b9a9e009e0ae5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A8B9A9E009E0AE5,
        GROUP_NAME,
        "count_rust_table_data_for_8a8b9a9e009e0ae5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a8b9a9e009e0ae5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a8b9a9e009e0ae5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a8b9a9e009e0ae5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a8b9a9e009e0ae5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a8b9a9e009e0ae5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a8b9a9e009e0ae5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a8b9a9e009e0ae5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a8b9a9e009e0ae5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a8b9a9e009e0ae5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a8b9a9e009e0ae5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a8b9a9e009e0ae5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a8b9a9e009e0ae5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a8b9a9e009e0ae5)]
    fn rust_8a8b9a9e009e0ae5(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a8b9a9e009e0ae5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a8b9a9e009e0ae5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A8B9A9E009E0AE5,
        GROUP_NAME,
        "count_rust_table_data_for_8a8b9a9e009e0ae5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a8b9a9e009e0ae5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a8b9a9e009e0ae5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a8b9a9e009e0ae5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a8b9a9e009e0ae5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a8b9a9e009e0ae5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a8b9a9e009e0ae5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a8b9a9e009e0ae5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a8b9a9e009e0ae5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a8b9a9e009e0ae5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a8b9a9e009e0ae5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a8b9a9e009e0ae5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a8b9a9e009e0ae5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a8b9a9e009e0ae5)]
    fn reference_8a8b9a9e009e0ae5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a8b9a9e009e0ae5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d177f930127443f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D177F930127443F,
        GROUP_NAME,
        "count_pcre_entity_canonical_8d177f930127443f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d177f930127443f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d177f930127443f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d177f930127443f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d177f930127443f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d177f930127443f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d177f930127443f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d177f930127443f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d177f930127443f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d177f930127443f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d177f930127443f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d177f930127443f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d177f930127443f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d177f930127443f)]
    fn native_8d177f930127443f(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d177f930127443f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d177f930127443f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D177F930127443F,
        GROUP_NAME,
        "count_rust_entity_canonical_8d177f930127443f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d177f930127443f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d177f930127443f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d177f930127443f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d177f930127443f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d177f930127443f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d177f930127443f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d177f930127443f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d177f930127443f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d177f930127443f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d177f930127443f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d177f930127443f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d177f930127443f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d177f930127443f)]
    fn rust_8d177f930127443f(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d177f930127443f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d177f930127443f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D177F930127443F,
        GROUP_NAME,
        "count_rust_entity_canonical_8d177f930127443f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d177f930127443f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d177f930127443f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d177f930127443f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d177f930127443f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d177f930127443f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d177f930127443f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d177f930127443f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d177f930127443f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d177f930127443f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d177f930127443f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d177f930127443f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d177f930127443f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d177f930127443f)]
    fn reference_8d177f930127443f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d177f930127443f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9154999e67c32ded(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9154999E67C32DED,
        GROUP_NAME,
        "count_pcre_i_delete_the_file_9154999e67c32ded"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9154999e67c32ded)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9154999e67c32ded)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9154999e67c32ded)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9154999e67c32ded)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9154999e67c32ded)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9154999e67c32ded)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9154999e67c32ded)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9154999e67c32ded)]
    #[bench::space_run(args = (8usize), setup = setup_native_9154999e67c32ded)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9154999e67c32ded)]
    #[bench::alternating(args = (10usize), setup = setup_native_9154999e67c32ded)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9154999e67c32ded)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9154999e67c32ded)]
    fn native_9154999e67c32ded(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9154999e67c32ded"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9154999e67c32ded(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9154999E67C32DED,
        GROUP_NAME,
        "count_rust_i_delete_the_file_9154999e67c32ded"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9154999e67c32ded)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9154999e67c32ded)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9154999e67c32ded)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9154999e67c32ded)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9154999e67c32ded)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9154999e67c32ded)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9154999e67c32ded)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9154999e67c32ded)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9154999e67c32ded)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9154999e67c32ded)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9154999e67c32ded)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9154999e67c32ded)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9154999e67c32ded)]
    fn rust_9154999e67c32ded(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9154999e67c32ded"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9154999e67c32ded(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9154999E67C32DED,
        GROUP_NAME,
        "count_rust_i_delete_the_file_9154999e67c32ded"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9154999e67c32ded)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9154999e67c32ded)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9154999e67c32ded)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9154999e67c32ded)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9154999e67c32ded)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9154999e67c32ded)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9154999e67c32ded)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9154999e67c32ded)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9154999e67c32ded)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9154999e67c32ded)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9154999e67c32ded)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9154999e67c32ded)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9154999e67c32ded)]
    fn reference_9154999e67c32ded(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9154999e67c32ded"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe82730a648245e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FE82730A648245E9, GROUP_NAME, "count_pcre_a_z_fe82730a648245e9")]
    #[bench::empty(args = (0usize), setup = setup_native_fe82730a648245e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe82730a648245e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe82730a648245e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe82730a648245e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe82730a648245e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe82730a648245e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe82730a648245e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe82730a648245e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe82730a648245e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe82730a648245e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe82730a648245e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe82730a648245e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe82730a648245e9)]
    fn native_fe82730a648245e9(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe82730a648245e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe82730a648245e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FE82730A648245E9, GROUP_NAME, "count_rust_a_z_fe82730a648245e9")]
    #[bench::empty(args = (0usize), setup = setup_rust_fe82730a648245e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe82730a648245e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe82730a648245e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe82730a648245e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe82730a648245e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe82730a648245e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe82730a648245e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe82730a648245e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe82730a648245e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe82730a648245e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe82730a648245e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe82730a648245e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe82730a648245e9)]
    fn rust_fe82730a648245e9(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe82730a648245e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe82730a648245e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE82730A648245E9,
        GROUP_NAME,
        "count_rust_a_z_fe82730a648245e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe82730a648245e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe82730a648245e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe82730a648245e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe82730a648245e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe82730a648245e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe82730a648245e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe82730a648245e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe82730a648245e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe82730a648245e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe82730a648245e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe82730a648245e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe82730a648245e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe82730a648245e9)]
    fn reference_fe82730a648245e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe82730a648245e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff2513734cdf93be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF2513734CDF93BE,
        GROUP_NAME,
        "count_pcre_i_have_a_blank_ff2513734cdf93be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff2513734cdf93be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff2513734cdf93be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff2513734cdf93be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff2513734cdf93be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff2513734cdf93be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff2513734cdf93be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff2513734cdf93be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff2513734cdf93be)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff2513734cdf93be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff2513734cdf93be)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff2513734cdf93be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff2513734cdf93be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff2513734cdf93be)]
    fn native_ff2513734cdf93be(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff2513734cdf93be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff2513734cdf93be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF2513734CDF93BE,
        GROUP_NAME,
        "count_rust_i_have_a_blank_ff2513734cdf93be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff2513734cdf93be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff2513734cdf93be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff2513734cdf93be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff2513734cdf93be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff2513734cdf93be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff2513734cdf93be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff2513734cdf93be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff2513734cdf93be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff2513734cdf93be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff2513734cdf93be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff2513734cdf93be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff2513734cdf93be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff2513734cdf93be)]
    fn rust_ff2513734cdf93be(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff2513734cdf93be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff2513734cdf93be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF2513734CDF93BE,
        GROUP_NAME,
        "count_rust_i_have_a_blank_ff2513734cdf93be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff2513734cdf93be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff2513734cdf93be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff2513734cdf93be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff2513734cdf93be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff2513734cdf93be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff2513734cdf93be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff2513734cdf93be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff2513734cdf93be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff2513734cdf93be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff2513734cdf93be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff2513734cdf93be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff2513734cdf93be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff2513734cdf93be)]
    fn reference_ff2513734cdf93be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff2513734cdf93be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf851489366f1b10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CF851489366F1B10, GROUP_NAME, "count_rust_a_z_cf851489366f1b10")]
    #[bench::empty(args = (0usize), setup = setup_rust_cf851489366f1b10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf851489366f1b10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf851489366f1b10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf851489366f1b10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf851489366f1b10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf851489366f1b10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf851489366f1b10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf851489366f1b10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf851489366f1b10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf851489366f1b10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf851489366f1b10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf851489366f1b10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf851489366f1b10)]
    fn rust_cf851489366f1b10(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf851489366f1b10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf851489366f1b10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF851489366F1B10,
        GROUP_NAME,
        "count_rust_a_z_cf851489366f1b10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf851489366f1b10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf851489366f1b10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf851489366f1b10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf851489366f1b10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf851489366f1b10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf851489366f1b10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf851489366f1b10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf851489366f1b10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf851489366f1b10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf851489366f1b10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf851489366f1b10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf851489366f1b10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf851489366f1b10)]
    fn reference_cf851489366f1b10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf851489366f1b10"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bbfb957005345b19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BBFB957005345B19,
        GROUP_NAME,
        "count_pcre_the_file_should_not_bbfb957005345b19"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bbfb957005345b19)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bbfb957005345b19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bbfb957005345b19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bbfb957005345b19)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bbfb957005345b19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bbfb957005345b19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bbfb957005345b19)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bbfb957005345b19)]
    #[bench::space_run(args = (8usize), setup = setup_native_bbfb957005345b19)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bbfb957005345b19)]
    #[bench::alternating(args = (10usize), setup = setup_native_bbfb957005345b19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bbfb957005345b19)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bbfb957005345b19)]
    fn native_bbfb957005345b19(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bbfb957005345b19"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbfb957005345b19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBFB957005345B19,
        GROUP_NAME,
        "count_rust_the_file_should_not_bbfb957005345b19"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbfb957005345b19)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbfb957005345b19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbfb957005345b19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbfb957005345b19)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbfb957005345b19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbfb957005345b19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbfb957005345b19)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbfb957005345b19)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbfb957005345b19)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbfb957005345b19)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbfb957005345b19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbfb957005345b19)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbfb957005345b19)]
    fn rust_bbfb957005345b19(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbfb957005345b19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbfb957005345b19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBFB957005345B19,
        GROUP_NAME,
        "count_rust_the_file_should_not_bbfb957005345b19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbfb957005345b19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbfb957005345b19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbfb957005345b19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbfb957005345b19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbfb957005345b19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbfb957005345b19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbfb957005345b19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbfb957005345b19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbfb957005345b19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbfb957005345b19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbfb957005345b19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbfb957005345b19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbfb957005345b19)]
    fn reference_bbfb957005345b19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbfb957005345b19"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5f0b6b97e54beb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5F0B6B97E54BEB0,
        GROUP_NAME,
        "count_pcre_the_directory_should_not_d5f0b6b97e54beb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5f0b6b97e54beb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5f0b6b97e54beb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5f0b6b97e54beb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5f0b6b97e54beb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5f0b6b97e54beb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5f0b6b97e54beb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5f0b6b97e54beb0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5f0b6b97e54beb0)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5f0b6b97e54beb0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5f0b6b97e54beb0)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5f0b6b97e54beb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5f0b6b97e54beb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5f0b6b97e54beb0)]
    fn native_d5f0b6b97e54beb0(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5f0b6b97e54beb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5f0b6b97e54beb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5F0B6B97E54BEB0,
        GROUP_NAME,
        "count_rust_the_directory_should_not_d5f0b6b97e54beb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5f0b6b97e54beb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5f0b6b97e54beb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5f0b6b97e54beb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5f0b6b97e54beb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5f0b6b97e54beb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5f0b6b97e54beb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5f0b6b97e54beb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5f0b6b97e54beb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5f0b6b97e54beb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5f0b6b97e54beb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5f0b6b97e54beb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5f0b6b97e54beb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5f0b6b97e54beb0)]
    fn rust_d5f0b6b97e54beb0(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5f0b6b97e54beb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5f0b6b97e54beb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5F0B6B97E54BEB0,
        GROUP_NAME,
        "count_rust_the_directory_should_not_d5f0b6b97e54beb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5f0b6b97e54beb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5f0b6b97e54beb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5f0b6b97e54beb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5f0b6b97e54beb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5f0b6b97e54beb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5f0b6b97e54beb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5f0b6b97e54beb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5f0b6b97e54beb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5f0b6b97e54beb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5f0b6b97e54beb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5f0b6b97e54beb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5f0b6b97e54beb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5f0b6b97e54beb0)]
    fn reference_d5f0b6b97e54beb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5f0b6b97e54beb0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30c257b5e9423306(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30C257B5E9423306,
        GROUP_NAME,
        "count_pcre_pattern_30c257b5e9423306"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30c257b5e9423306)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30c257b5e9423306)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30c257b5e9423306)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30c257b5e9423306)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30c257b5e9423306)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30c257b5e9423306)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30c257b5e9423306)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30c257b5e9423306)]
    #[bench::space_run(args = (8usize), setup = setup_native_30c257b5e9423306)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30c257b5e9423306)]
    #[bench::alternating(args = (10usize), setup = setup_native_30c257b5e9423306)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30c257b5e9423306)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30c257b5e9423306)]
    fn native_30c257b5e9423306(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30c257b5e9423306"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30c257b5e9423306(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30C257B5E9423306,
        GROUP_NAME,
        "count_rust_pattern_30c257b5e9423306"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30c257b5e9423306)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30c257b5e9423306)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30c257b5e9423306)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30c257b5e9423306)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30c257b5e9423306)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30c257b5e9423306)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30c257b5e9423306)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30c257b5e9423306)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30c257b5e9423306)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30c257b5e9423306)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30c257b5e9423306)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30c257b5e9423306)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30c257b5e9423306)]
    fn rust_30c257b5e9423306(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30c257b5e9423306"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30c257b5e9423306(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30C257B5E9423306,
        GROUP_NAME,
        "count_rust_pattern_30c257b5e9423306"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30c257b5e9423306)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30c257b5e9423306)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30c257b5e9423306)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30c257b5e9423306)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30c257b5e9423306)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30c257b5e9423306)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30c257b5e9423306)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30c257b5e9423306)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30c257b5e9423306)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30c257b5e9423306)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30c257b5e9423306)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30c257b5e9423306)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30c257b5e9423306)]
    fn reference_30c257b5e9423306(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30c257b5e9423306"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c586468a4d48195e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C586468A4D48195E,
        GROUP_NAME,
        "count_rust_head1_name_s_c586468a4d48195e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c586468a4d48195e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c586468a4d48195e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c586468a4d48195e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c586468a4d48195e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c586468a4d48195e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c586468a4d48195e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c586468a4d48195e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c586468a4d48195e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c586468a4d48195e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c586468a4d48195e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c586468a4d48195e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c586468a4d48195e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c586468a4d48195e)]
    fn rust_c586468a4d48195e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c586468a4d48195e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c586468a4d48195e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C586468A4D48195E,
        GROUP_NAME,
        "count_rust_head1_name_s_c586468a4d48195e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c586468a4d48195e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c586468a4d48195e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c586468a4d48195e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c586468a4d48195e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c586468a4d48195e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c586468a4d48195e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c586468a4d48195e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c586468a4d48195e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c586468a4d48195e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c586468a4d48195e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c586468a4d48195e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c586468a4d48195e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c586468a4d48195e)]
    fn reference_c586468a4d48195e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c586468a4d48195e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d411f27dab02c3b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D411F27DAB02C3B8,
        GROUP_NAME,
        "count_rust_yaml_d_z_d411f27dab02c3b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d411f27dab02c3b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d411f27dab02c3b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d411f27dab02c3b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d411f27dab02c3b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d411f27dab02c3b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d411f27dab02c3b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d411f27dab02c3b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d411f27dab02c3b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d411f27dab02c3b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d411f27dab02c3b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d411f27dab02c3b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d411f27dab02c3b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d411f27dab02c3b8)]
    fn rust_d411f27dab02c3b8(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d411f27dab02c3b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d411f27dab02c3b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D411F27DAB02C3B8,
        GROUP_NAME,
        "count_rust_yaml_d_z_d411f27dab02c3b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d411f27dab02c3b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d411f27dab02c3b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d411f27dab02c3b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d411f27dab02c3b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d411f27dab02c3b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d411f27dab02c3b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d411f27dab02c3b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d411f27dab02c3b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d411f27dab02c3b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d411f27dab02c3b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d411f27dab02c3b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d411f27dab02c3b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d411f27dab02c3b8)]
    fn reference_d411f27dab02c3b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d411f27dab02c3b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df0d1ee52fc50267(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF0D1EE52FC50267,
        GROUP_NAME,
        "count_pcre_1_9_d_1_df0d1ee52fc50267"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df0d1ee52fc50267)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df0d1ee52fc50267)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df0d1ee52fc50267)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df0d1ee52fc50267)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df0d1ee52fc50267)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df0d1ee52fc50267)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df0d1ee52fc50267)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df0d1ee52fc50267)]
    #[bench::space_run(args = (8usize), setup = setup_native_df0d1ee52fc50267)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df0d1ee52fc50267)]
    #[bench::alternating(args = (10usize), setup = setup_native_df0d1ee52fc50267)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df0d1ee52fc50267)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df0d1ee52fc50267)]
    fn native_df0d1ee52fc50267(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df0d1ee52fc50267"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df0d1ee52fc50267(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF0D1EE52FC50267,
        GROUP_NAME,
        "count_rust_1_9_d_1_df0d1ee52fc50267"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df0d1ee52fc50267)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df0d1ee52fc50267)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df0d1ee52fc50267)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df0d1ee52fc50267)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df0d1ee52fc50267)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df0d1ee52fc50267)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df0d1ee52fc50267)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df0d1ee52fc50267)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df0d1ee52fc50267)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df0d1ee52fc50267)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df0d1ee52fc50267)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df0d1ee52fc50267)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df0d1ee52fc50267)]
    fn rust_df0d1ee52fc50267(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df0d1ee52fc50267"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df0d1ee52fc50267(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF0D1EE52FC50267,
        GROUP_NAME,
        "count_rust_1_9_d_1_df0d1ee52fc50267"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df0d1ee52fc50267)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df0d1ee52fc50267)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df0d1ee52fc50267)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df0d1ee52fc50267)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df0d1ee52fc50267)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df0d1ee52fc50267)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df0d1ee52fc50267)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df0d1ee52fc50267)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df0d1ee52fc50267)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df0d1ee52fc50267)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df0d1ee52fc50267)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df0d1ee52fc50267)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df0d1ee52fc50267)]
    fn reference_df0d1ee52fc50267(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df0d1ee52fc50267"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73f8076a85784009(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73F8076A85784009,
        GROUP_NAME,
        "count_pcre_on_a_z_1_73f8076a85784009"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73f8076a85784009)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73f8076a85784009)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73f8076a85784009)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73f8076a85784009)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73f8076a85784009)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73f8076a85784009)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73f8076a85784009)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73f8076a85784009)]
    #[bench::space_run(args = (8usize), setup = setup_native_73f8076a85784009)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73f8076a85784009)]
    #[bench::alternating(args = (10usize), setup = setup_native_73f8076a85784009)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73f8076a85784009)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73f8076a85784009)]
    fn native_73f8076a85784009(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73f8076a85784009"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73f8076a85784009(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_73F8076A85784009,
        GROUP_NAME,
        "count_rust_on_a_z_1_73f8076a85784009"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_73f8076a85784009)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73f8076a85784009)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73f8076a85784009)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73f8076a85784009)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73f8076a85784009)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73f8076a85784009)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73f8076a85784009)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73f8076a85784009)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73f8076a85784009)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73f8076a85784009)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73f8076a85784009)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73f8076a85784009)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73f8076a85784009)]
    fn rust_73f8076a85784009(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73f8076a85784009"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73f8076a85784009(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73F8076A85784009,
        GROUP_NAME,
        "count_rust_on_a_z_1_73f8076a85784009"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73f8076a85784009)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73f8076a85784009)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73f8076a85784009)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73f8076a85784009)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73f8076a85784009)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73f8076a85784009)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73f8076a85784009)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73f8076a85784009)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73f8076a85784009)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73f8076a85784009)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73f8076a85784009)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73f8076a85784009)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73f8076a85784009)]
    fn reference_73f8076a85784009(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73f8076a85784009"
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
                criterion::BenchmarkId::new(NATIVE_B8B41E21FBB89601.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8b41e21fbb89601(regime);
                    bencher.iter(|| native_b8b41e21fbb89601(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8B41E21FBB89601.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8b41e21fbb89601(regime);
                    bencher.iter(|| rust_b8b41e21fbb89601(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8B41E21FBB89601.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8b41e21fbb89601(regime);
                    bencher.iter(|| reference_b8b41e21fbb89601(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C59D4E29142249EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c59d4e29142249eb(regime);
                    bencher.iter(|| rust_c59d4e29142249eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C59D4E29142249EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c59d4e29142249eb(regime);
                    bencher.iter(|| reference_c59d4e29142249eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0E622A65C60921D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0e622a65c60921d(regime);
                    bencher.iter(|| native_f0e622a65c60921d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0E622A65C60921D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0e622a65c60921d(regime);
                    bencher.iter(|| rust_f0e622a65c60921d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0E622A65C60921D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0e622a65c60921d(regime);
                    bencher.iter(|| reference_f0e622a65c60921d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D244BF492B3A273.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d244bf492b3a273(regime);
                    bencher.iter(|| native_3d244bf492b3a273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D244BF492B3A273.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d244bf492b3a273(regime);
                    bencher.iter(|| rust_3d244bf492b3a273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D244BF492B3A273.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d244bf492b3a273(regime);
                    bencher.iter(|| reference_3d244bf492b3a273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_319D0F23075D82C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_319d0f23075d82c7(regime);
                    bencher.iter(|| native_319d0f23075d82c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_319D0F23075D82C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_319d0f23075d82c7(regime);
                    bencher.iter(|| rust_319d0f23075d82c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_319D0F23075D82C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_319d0f23075d82c7(regime);
                    bencher.iter(|| reference_319d0f23075d82c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_628D64A6715F1A90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_628d64a6715f1a90(regime);
                    bencher.iter(|| native_628d64a6715f1a90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_628D64A6715F1A90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_628d64a6715f1a90(regime);
                    bencher.iter(|| rust_628d64a6715f1a90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_628D64A6715F1A90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_628d64a6715f1a90(regime);
                    bencher.iter(|| reference_628d64a6715f1a90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77D57ACB97350558.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77d57acb97350558(regime);
                    bencher.iter(|| native_77d57acb97350558(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77D57ACB97350558.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77d57acb97350558(regime);
                    bencher.iter(|| rust_77d57acb97350558(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77D57ACB97350558.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77d57acb97350558(regime);
                    bencher.iter(|| reference_77d57acb97350558(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7DDFBE1823321122.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ddfbe1823321122(regime);
                    bencher.iter(|| native_7ddfbe1823321122(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DDFBE1823321122.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ddfbe1823321122(regime);
                    bencher.iter(|| rust_7ddfbe1823321122(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DDFBE1823321122.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ddfbe1823321122(regime);
                    bencher.iter(|| reference_7ddfbe1823321122(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9376670DBCFA5595.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9376670dbcfa5595(regime);
                    bencher.iter(|| native_9376670dbcfa5595(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9376670DBCFA5595.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9376670dbcfa5595(regime);
                    bencher.iter(|| rust_9376670dbcfa5595(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9376670DBCFA5595.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9376670dbcfa5595(regime);
                    bencher.iter(|| reference_9376670dbcfa5595(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9FCBC69274521044.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9fcbc69274521044(regime);
                    bencher.iter(|| native_9fcbc69274521044(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FCBC69274521044.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9fcbc69274521044(regime);
                    bencher.iter(|| rust_9fcbc69274521044(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FCBC69274521044.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fcbc69274521044(regime);
                    bencher.iter(|| reference_9fcbc69274521044(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2510F140B4D9596C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2510f140b4d9596c(regime);
                    bencher.iter(|| native_2510f140b4d9596c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2510F140B4D9596C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2510f140b4d9596c(regime);
                    bencher.iter(|| rust_2510f140b4d9596c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2510F140B4D9596C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2510f140b4d9596c(regime);
                    bencher.iter(|| reference_2510f140b4d9596c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4BD1213ACBB5127.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4bd1213acbb5127(regime);
                    bencher.iter(|| native_e4bd1213acbb5127(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4BD1213ACBB5127.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4bd1213acbb5127(regime);
                    bencher.iter(|| rust_e4bd1213acbb5127(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4BD1213ACBB5127.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4bd1213acbb5127(regime);
                    bencher.iter(|| reference_e4bd1213acbb5127(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0884C7047145BA89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0884c7047145ba89(regime);
                    bencher.iter(|| native_0884c7047145ba89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0884C7047145BA89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0884c7047145ba89(regime);
                    bencher.iter(|| rust_0884c7047145ba89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0884C7047145BA89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0884c7047145ba89(regime);
                    bencher.iter(|| reference_0884c7047145ba89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C7643EC9920F1E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c7643ec9920f1e4(regime);
                    bencher.iter(|| native_0c7643ec9920f1e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C7643EC9920F1E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c7643ec9920f1e4(regime);
                    bencher.iter(|| rust_0c7643ec9920f1e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C7643EC9920F1E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c7643ec9920f1e4(regime);
                    bencher.iter(|| reference_0c7643ec9920f1e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31942617F9C2AAD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31942617f9c2aad7(regime);
                    bencher.iter(|| native_31942617f9c2aad7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31942617F9C2AAD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31942617f9c2aad7(regime);
                    bencher.iter(|| rust_31942617f9c2aad7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31942617F9C2AAD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31942617f9c2aad7(regime);
                    bencher.iter(|| reference_31942617f9c2aad7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F28B53E7E388F6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f28b53e7e388f6f(regime);
                    bencher.iter(|| native_3f28b53e7e388f6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F28B53E7E388F6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f28b53e7e388f6f(regime);
                    bencher.iter(|| rust_3f28b53e7e388f6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F28B53E7E388F6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f28b53e7e388f6f(regime);
                    bencher.iter(|| reference_3f28b53e7e388f6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_741EB5BA6650E41A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_741eb5ba6650e41a(regime);
                    bencher.iter(|| native_741eb5ba6650e41a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_741EB5BA6650E41A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_741eb5ba6650e41a(regime);
                    bencher.iter(|| rust_741eb5ba6650e41a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_741EB5BA6650E41A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_741eb5ba6650e41a(regime);
                    bencher.iter(|| reference_741eb5ba6650e41a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_85EB6D315273C4EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_85eb6d315273c4ea(regime);
                    bencher.iter(|| native_85eb6d315273c4ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85EB6D315273C4EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85eb6d315273c4ea(regime);
                    bencher.iter(|| rust_85eb6d315273c4ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85EB6D315273C4EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85eb6d315273c4ea(regime);
                    bencher.iter(|| reference_85eb6d315273c4ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89BE4F5020806615.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89be4f5020806615(regime);
                    bencher.iter(|| native_89be4f5020806615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89BE4F5020806615.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89be4f5020806615(regime);
                    bencher.iter(|| rust_89be4f5020806615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89BE4F5020806615.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89be4f5020806615(regime);
                    bencher.iter(|| reference_89be4f5020806615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A8B9A9E009E0AE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a8b9a9e009e0ae5(regime);
                    bencher.iter(|| native_8a8b9a9e009e0ae5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A8B9A9E009E0AE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a8b9a9e009e0ae5(regime);
                    bencher.iter(|| rust_8a8b9a9e009e0ae5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A8B9A9E009E0AE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a8b9a9e009e0ae5(regime);
                    bencher.iter(|| reference_8a8b9a9e009e0ae5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D177F930127443F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d177f930127443f(regime);
                    bencher.iter(|| native_8d177f930127443f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D177F930127443F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d177f930127443f(regime);
                    bencher.iter(|| rust_8d177f930127443f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D177F930127443F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d177f930127443f(regime);
                    bencher.iter(|| reference_8d177f930127443f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9154999E67C32DED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9154999e67c32ded(regime);
                    bencher.iter(|| native_9154999e67c32ded(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9154999E67C32DED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9154999e67c32ded(regime);
                    bencher.iter(|| rust_9154999e67c32ded(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9154999E67C32DED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9154999e67c32ded(regime);
                    bencher.iter(|| reference_9154999e67c32ded(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE82730A648245E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe82730a648245e9(regime);
                    bencher.iter(|| native_fe82730a648245e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE82730A648245E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe82730a648245e9(regime);
                    bencher.iter(|| rust_fe82730a648245e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE82730A648245E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe82730a648245e9(regime);
                    bencher.iter(|| reference_fe82730a648245e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF2513734CDF93BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff2513734cdf93be(regime);
                    bencher.iter(|| native_ff2513734cdf93be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF2513734CDF93BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff2513734cdf93be(regime);
                    bencher.iter(|| rust_ff2513734cdf93be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF2513734CDF93BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff2513734cdf93be(regime);
                    bencher.iter(|| reference_ff2513734cdf93be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF851489366F1B10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf851489366f1b10(regime);
                    bencher.iter(|| rust_cf851489366f1b10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF851489366F1B10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf851489366f1b10(regime);
                    bencher.iter(|| reference_cf851489366f1b10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBFB957005345B19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bbfb957005345b19(regime);
                    bencher.iter(|| native_bbfb957005345b19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBFB957005345B19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbfb957005345b19(regime);
                    bencher.iter(|| rust_bbfb957005345b19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBFB957005345B19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbfb957005345b19(regime);
                    bencher.iter(|| reference_bbfb957005345b19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5F0B6B97E54BEB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5f0b6b97e54beb0(regime);
                    bencher.iter(|| native_d5f0b6b97e54beb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5F0B6B97E54BEB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5f0b6b97e54beb0(regime);
                    bencher.iter(|| rust_d5f0b6b97e54beb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5F0B6B97E54BEB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5f0b6b97e54beb0(regime);
                    bencher.iter(|| reference_d5f0b6b97e54beb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30C257B5E9423306.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30c257b5e9423306(regime);
                    bencher.iter(|| native_30c257b5e9423306(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30C257B5E9423306.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30c257b5e9423306(regime);
                    bencher.iter(|| rust_30c257b5e9423306(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30C257B5E9423306.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30c257b5e9423306(regime);
                    bencher.iter(|| reference_30c257b5e9423306(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C586468A4D48195E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c586468a4d48195e(regime);
                    bencher.iter(|| rust_c586468a4d48195e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C586468A4D48195E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c586468a4d48195e(regime);
                    bencher.iter(|| reference_c586468a4d48195e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D411F27DAB02C3B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d411f27dab02c3b8(regime);
                    bencher.iter(|| rust_d411f27dab02c3b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D411F27DAB02C3B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d411f27dab02c3b8(regime);
                    bencher.iter(|| reference_d411f27dab02c3b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF0D1EE52FC50267.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df0d1ee52fc50267(regime);
                    bencher.iter(|| native_df0d1ee52fc50267(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF0D1EE52FC50267.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df0d1ee52fc50267(regime);
                    bencher.iter(|| rust_df0d1ee52fc50267(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF0D1EE52FC50267.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df0d1ee52fc50267(regime);
                    bencher.iter(|| reference_df0d1ee52fc50267(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73F8076A85784009.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73f8076a85784009(regime);
                    bencher.iter(|| native_73f8076a85784009(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73F8076A85784009.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73f8076a85784009(regime);
                    bencher.iter(|| rust_73f8076a85784009(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73F8076A85784009.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73f8076a85784009(regime);
                    bencher.iter(|| reference_73f8076a85784009(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_B8B41E21FBB89601 , RUST_B8B41E21FBB89601 , REFERENCE_B8B41E21FBB89601 , RUST_C59D4E29142249EB , REFERENCE_C59D4E29142249EB , NATIVE_F0E622A65C60921D , RUST_F0E622A65C60921D , REFERENCE_F0E622A65C60921D , NATIVE_3D244BF492B3A273 , RUST_3D244BF492B3A273 , REFERENCE_3D244BF492B3A273 , NATIVE_319D0F23075D82C7 , RUST_319D0F23075D82C7 , REFERENCE_319D0F23075D82C7 , NATIVE_628D64A6715F1A90 , RUST_628D64A6715F1A90 , REFERENCE_628D64A6715F1A90 , NATIVE_77D57ACB97350558 , RUST_77D57ACB97350558 , REFERENCE_77D57ACB97350558 , NATIVE_7DDFBE1823321122 , RUST_7DDFBE1823321122 , REFERENCE_7DDFBE1823321122 , NATIVE_9376670DBCFA5595 , RUST_9376670DBCFA5595 , REFERENCE_9376670DBCFA5595 , NATIVE_9FCBC69274521044 , RUST_9FCBC69274521044 , REFERENCE_9FCBC69274521044 , NATIVE_2510F140B4D9596C , RUST_2510F140B4D9596C , REFERENCE_2510F140B4D9596C , NATIVE_E4BD1213ACBB5127 , RUST_E4BD1213ACBB5127 , REFERENCE_E4BD1213ACBB5127 , NATIVE_0884C7047145BA89 , RUST_0884C7047145BA89 , REFERENCE_0884C7047145BA89 , NATIVE_0C7643EC9920F1E4 , RUST_0C7643EC9920F1E4 , REFERENCE_0C7643EC9920F1E4 , NATIVE_31942617F9C2AAD7 , RUST_31942617F9C2AAD7 , REFERENCE_31942617F9C2AAD7 , NATIVE_3F28B53E7E388F6F , RUST_3F28B53E7E388F6F , REFERENCE_3F28B53E7E388F6F , NATIVE_741EB5BA6650E41A , RUST_741EB5BA6650E41A , REFERENCE_741EB5BA6650E41A , NATIVE_85EB6D315273C4EA , RUST_85EB6D315273C4EA , REFERENCE_85EB6D315273C4EA , NATIVE_89BE4F5020806615 , RUST_89BE4F5020806615 , REFERENCE_89BE4F5020806615 , NATIVE_8A8B9A9E009E0AE5 , RUST_8A8B9A9E009E0AE5 , REFERENCE_8A8B9A9E009E0AE5 , NATIVE_8D177F930127443F , RUST_8D177F930127443F , REFERENCE_8D177F930127443F , NATIVE_9154999E67C32DED , RUST_9154999E67C32DED , REFERENCE_9154999E67C32DED , NATIVE_FE82730A648245E9 , RUST_FE82730A648245E9 , REFERENCE_FE82730A648245E9 , NATIVE_FF2513734CDF93BE , RUST_FF2513734CDF93BE , REFERENCE_FF2513734CDF93BE , RUST_CF851489366F1B10 , REFERENCE_CF851489366F1B10 , NATIVE_BBFB957005345B19 , RUST_BBFB957005345B19 , REFERENCE_BBFB957005345B19 , NATIVE_D5F0B6B97E54BEB0 , RUST_D5F0B6B97E54BEB0 , REFERENCE_D5F0B6B97E54BEB0 , NATIVE_30C257B5E9423306 , RUST_30C257B5E9423306 , REFERENCE_30C257B5E9423306 , RUST_C586468A4D48195E , REFERENCE_C586468A4D48195E , RUST_D411F27DAB02C3B8 , REFERENCE_D411F27DAB02C3B8 , NATIVE_DF0D1EE52FC50267 , RUST_DF0D1EE52FC50267 , REFERENCE_DF0D1EE52FC50267 , NATIVE_73F8076A85784009 , RUST_73F8076A85784009 , REFERENCE_73F8076A85784009] , } , } ,);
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
