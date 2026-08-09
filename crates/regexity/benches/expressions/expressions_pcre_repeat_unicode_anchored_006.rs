//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_006";
regexity::regex!(Native0, "^(\\s*)\\[([[:word:]]+)\\](\\s*)$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(\\s*)\\[([[:word:]]+)\\](\\s*)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(.*):([0-9]+):\\(.*?([0-9]+)\\)(.*)$",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(.*):([0-9]+):\\(.*?([0-9]+)\\)(.*)$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^([^\\t]*)\\t(.*)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^([^\\t]*)\\t(.*)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(?<ref>[^:]*):(?<path>[^\\x00]*)\\x00(?<startline>\\d+)\\x00",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(?<ref>[^:]*):(?<path>[^\\x00]*)\\x00(?<startline>\\d+)\\x00",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\A(?<ref>[^:]*):(?<path>[^\\x00]*)\\x00",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\A(?<ref>[^:]*):(?<path>[^\\x00]*)\\x00",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(\\s*)MAJOR(\\s*)= .*?$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(\\s*)MAJOR(\\s*)= .*?$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(\\s*)PRE(\\s*)= .*?$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(\\s*)PRE(\\s*)= .*?$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(\\s*)MINOR(\\s*)= .*?$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(\\s*)MINOR(\\s*)= .*?$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(\\s*)TINY(\\s*)= .*?$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(\\s*)TINY(\\s*)= .*?$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(.*)ENDCI--->", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(.*)ENDCI--->", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^([^\\.]*)\\.settings$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^([^\\.]*)\\.settings$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^(\\s*)/\\*\\*$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(\\s*)/\\*\\*$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^(.*)_[0-9]+$", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(.*)_[0-9]+$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^([^']*)'[^']*'(.*)$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^([^']*)'[^']*'(.*)$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(.*)\\# ~~start~~.*\\# ~~end~~[^\\n]*(.*)$",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(.*)\\# ~~start~~.*\\# ~~end~~[^\\n]*(.*)$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(\\d)\\.(\\d\\d\\d)_?(\\d\\d\\d)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(\\d)\\.(\\d\\d\\d)_?(\\d\\d\\d)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(iBrowser/Mini)(\\d+).(\\d+)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(iBrowser/Mini)(\\d+).(\\d+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(ureq)[/ ](\\d+)\\.(\\d+).(\\d+)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(ureq)[/ ](\\d+)\\.(\\d+).(\\d+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^(Luminary)[Stage]+/(\\d+) CFNetwork",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^(Luminary)[Stage]+/(\\d+) CFNetwork",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(go-cli)\\s(\\d+)\\.(\\d+).(\\S+)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(go-cli)\\s(\\d+)\\.(\\d+).(\\S+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(rclone)/v(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(rclone)/v(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(Roku)/DVP-(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(Roku)/DVP-(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(http\\.rb)/(\\d+)\\.(\\d+).(\\d+)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(http\\.rb)/(\\d+)\\.(\\d+).(\\d+)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(GuzzleHttp)/(\\d+)\\.(\\d+).(\\d+)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^(GuzzleHttp)/(\\d+)\\.(\\d+).(\\d+)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(rusoto)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(rusoto)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(sap-leonardo-iot-sdk-nodejs) \\/ (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^(sap-leonardo-iot-sdk-nodejs) \\/ (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(surveyon)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(surveyon)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(cf)\\/(\\d+)\\.(\\d+)\\.(\\S+)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(cf)\\/(\\d+)\\.(\\d+)\\.(\\S+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(date)\\[(.+)\\]$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(date)\\[(.+)\\]$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^(LG)-([^;/]{1,100})/ Mozilla/.{0,200}; Android",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^(LG)-([^;/]{1,100})/ Mozilla/.{0,200}; Android",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(Roku)/DVP-\\d+\\.\\d+", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(Roku)/DVP-\\d+\\.\\d+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(ENV NODE_VERSION)=.*", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(ENV NODE_VERSION)=.*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10052usize,
        id: "bb0bcb842e00c29d",
        pattern: "^(\\s*)\\[([[:word:]]+)\\](\\s*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/settings/ini_file.rb",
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
        index: 8854usize,
        id: "beebb2b67d0fc751",
        pattern: "^(.*):([0-9]+):\\(.*?([0-9]+)\\)(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Generic/Sniffs/Debug/ClosureLinterSniff.php",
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
        index: 9815usize,
        id: "9d6ff41be1292eff",
        pattern: "^([^\\t]*)\\t(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/tab.pm",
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
        index: 9375usize,
        id: "777a5ddc4c44caac",
        pattern: "^(?<ref>[^:]*):(?<path>[^\\x00]*)\\x00(?<startline>\\d+)\\x00",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/search/found_blob.rb",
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
        index: 7018usize,
        id: "229cfecd9d212118",
        pattern: "\\A(?<ref>[^:]*):(?<path>[^\\x00]*)\\x00",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/search/found_blob.rb",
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
        index: 10044usize,
        id: "0eeda85822d2e2b6",
        pattern: "^(\\s*)MAJOR(\\s*)= .*?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/tools/releaser/lib/releaser.rb",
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
        index: 10046usize,
        id: "5948ed746d6b738a",
        pattern: "^(\\s*)PRE(\\s*)= .*?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/tools/releaser/lib/releaser.rb",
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
        index: 10045usize,
        id: "c69ce092846d9e22",
        pattern: "^(\\s*)MINOR(\\s*)= .*?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/tools/releaser/lib/releaser.rb",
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
        index: 10047usize,
        id: "dfdbd89dd3683fb9",
        pattern: "^(\\s*)TINY(\\s*)= .*?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/tools/releaser/lib/releaser.rb",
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
        index: 8859usize,
        id: "e8d0974011033016",
        pattern: "^(.*)ENDCI--->",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/core/Output.php",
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
        index: 9804usize,
        id: "26f1f6d2364e5e33",
        pattern: "^([^\\.]*)\\.settings$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/system/src/EventSubscriber/ConfigCacheTag.php",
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
        index: 10042usize,
        id: "cece37a32f3a6648",
        pattern: "^(\\s*)/\\*\\*$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/build/controllers/PhpDocController.php",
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
        index: 8870usize,
        id: "e57db03a5836bbc6",
        pattern: "^(.*)_[0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/DBStats/MySQLMetadataProvider.php",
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
        index: 9766usize,
        id: "768bbce3caf7d6b3",
        pattern: "^([^']*)'[^']*'(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_message_part.php",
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
        index: 8863usize,
        id: "a8a72bef63fa2318",
        pattern: "^(.*)\\# ~~start~~.*\\# ~~end~~[^\\n]*(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Tools.php",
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
        index: 9945usize,
        id: "10cf1900e21d5a46",
        pattern: "^(\\d)\\.(\\d\\d\\d)_?(\\d\\d\\d)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/spamc/version.h.pl",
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
        index: 10199usize,
        id: "92686175c9c8e583",
        pattern: "^(iBrowser/Mini)(\\d+).(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10278usize,
        id: "388136deb3e1f584",
        pattern: "^(ureq)[/ ](\\d+)\\.(\\d+).(\\d+)",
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
        index: 9572usize,
        id: "e34fdadf6501baa6",
        pattern: "^(Luminary)[Stage]+/(\\d+) CFNetwork",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10153usize,
        id: "1a09c290eec96251",
        pattern: "^(go-cli)\\s(\\d+)\\.(\\d+).(\\S+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10246usize,
        id: "2073593636efe1e8",
        pattern: "^(rclone)/v(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9591usize,
        id: "65dd7be6bb041643",
        pattern: "^(Roku)/DVP-(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10161usize,
        id: "d09643cd25f905ad",
        pattern: "^(http\\.rb)/(\\d+)\\.(\\d+).(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9558usize,
        id: "f2ec1d3919c1075c",
        pattern: "^(GuzzleHttp)/(\\d+)\\.(\\d+).(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10251usize,
        id: "7749de41a9c29863",
        pattern: "^(rusoto)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10252usize,
        id: "b076018bf873c7d4",
        pattern: "^(sap-leonardo-iot-sdk-nodejs) \\/ (\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10262usize,
        id: "e82ac89272058f50",
        pattern: "^(surveyon)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10120usize,
        id: "ed24f9ad8ebe84b9",
        pattern: "^(cf)\\/(\\d+)\\.(\\d+)\\.(\\S+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10128usize,
        id: "53c651f0b082c40e",
        pattern: "^(date)\\[(.+)\\]$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_ldap.php",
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
        index: 9565usize,
        id: "a67542a65a90f407",
        pattern: "^(LG)-([^;/]{1,100})/ Mozilla/.{0,200}; Android",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9592usize,
        id: "bd1c842387039a29",
        pattern: "^(Roku)/DVP-\\d+\\.\\d+",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9547usize,
        id: "db4c3c14b5e40b0f",
        pattern: "^(ENV NODE_VERSION)=.*",
        engine: "POSIX ERE (GNU sed)",
        url: "https://github.com/nodejs/docker-node/blob/795ea2f809c1d7a04447f654cab8ae939c64a7b4/update.sh",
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
    fn setup_native_bb0bcb842e00c29d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB0BCB842E00C29D,
        GROUP_NAME,
        "count_pcre_s_word_s_bb0bcb842e00c29d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb0bcb842e00c29d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb0bcb842e00c29d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb0bcb842e00c29d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb0bcb842e00c29d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb0bcb842e00c29d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb0bcb842e00c29d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb0bcb842e00c29d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb0bcb842e00c29d)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb0bcb842e00c29d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb0bcb842e00c29d)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb0bcb842e00c29d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb0bcb842e00c29d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb0bcb842e00c29d)]
    fn native_bb0bcb842e00c29d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb0bcb842e00c29d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb0bcb842e00c29d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB0BCB842E00C29D,
        GROUP_NAME,
        "count_rust_s_word_s_bb0bcb842e00c29d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb0bcb842e00c29d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb0bcb842e00c29d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb0bcb842e00c29d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb0bcb842e00c29d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb0bcb842e00c29d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb0bcb842e00c29d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb0bcb842e00c29d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb0bcb842e00c29d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb0bcb842e00c29d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb0bcb842e00c29d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb0bcb842e00c29d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb0bcb842e00c29d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb0bcb842e00c29d)]
    fn rust_bb0bcb842e00c29d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb0bcb842e00c29d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb0bcb842e00c29d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB0BCB842E00C29D,
        GROUP_NAME,
        "count_rust_s_word_s_bb0bcb842e00c29d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb0bcb842e00c29d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb0bcb842e00c29d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb0bcb842e00c29d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb0bcb842e00c29d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb0bcb842e00c29d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb0bcb842e00c29d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb0bcb842e00c29d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb0bcb842e00c29d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb0bcb842e00c29d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb0bcb842e00c29d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb0bcb842e00c29d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb0bcb842e00c29d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb0bcb842e00c29d)]
    fn reference_bb0bcb842e00c29d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb0bcb842e00c29d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_beebb2b67d0fc751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BEEBB2B67D0FC751,
        GROUP_NAME,
        "count_pcre_0_9_0_9_beebb2b67d0fc751"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_beebb2b67d0fc751)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_beebb2b67d0fc751)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_beebb2b67d0fc751)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_beebb2b67d0fc751)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_beebb2b67d0fc751)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_beebb2b67d0fc751)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_beebb2b67d0fc751)]
    #[bench::zero_run(args = (7usize), setup = setup_native_beebb2b67d0fc751)]
    #[bench::space_run(args = (8usize), setup = setup_native_beebb2b67d0fc751)]
    #[bench::newline_run(args = (9usize), setup = setup_native_beebb2b67d0fc751)]
    #[bench::alternating(args = (10usize), setup = setup_native_beebb2b67d0fc751)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_beebb2b67d0fc751)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_beebb2b67d0fc751)]
    fn native_beebb2b67d0fc751(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_beebb2b67d0fc751"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_beebb2b67d0fc751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEEBB2B67D0FC751,
        GROUP_NAME,
        "count_rust_0_9_0_9_beebb2b67d0fc751"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_beebb2b67d0fc751)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_beebb2b67d0fc751)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_beebb2b67d0fc751)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_beebb2b67d0fc751)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_beebb2b67d0fc751)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_beebb2b67d0fc751)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_beebb2b67d0fc751)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_beebb2b67d0fc751)]
    #[bench::space_run(args = (8usize), setup = setup_rust_beebb2b67d0fc751)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_beebb2b67d0fc751)]
    #[bench::alternating(args = (10usize), setup = setup_rust_beebb2b67d0fc751)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_beebb2b67d0fc751)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_beebb2b67d0fc751)]
    fn rust_beebb2b67d0fc751(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_beebb2b67d0fc751"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_beebb2b67d0fc751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEEBB2B67D0FC751,
        GROUP_NAME,
        "count_rust_0_9_0_9_beebb2b67d0fc751"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_beebb2b67d0fc751)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_beebb2b67d0fc751)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_beebb2b67d0fc751)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_beebb2b67d0fc751)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_beebb2b67d0fc751)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_beebb2b67d0fc751)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_beebb2b67d0fc751)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_beebb2b67d0fc751)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_beebb2b67d0fc751)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_beebb2b67d0fc751)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_beebb2b67d0fc751)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_beebb2b67d0fc751)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_beebb2b67d0fc751)]
    fn reference_beebb2b67d0fc751(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_beebb2b67d0fc751"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d6ff41be1292eff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_9D6FF41BE1292EFF, GROUP_NAME, "count_pcre_t_t_9d6ff41be1292eff")]
    #[bench::empty(args = (0usize), setup = setup_native_9d6ff41be1292eff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d6ff41be1292eff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d6ff41be1292eff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d6ff41be1292eff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d6ff41be1292eff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d6ff41be1292eff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d6ff41be1292eff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d6ff41be1292eff)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d6ff41be1292eff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d6ff41be1292eff)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d6ff41be1292eff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d6ff41be1292eff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d6ff41be1292eff)]
    fn native_9d6ff41be1292eff(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d6ff41be1292eff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d6ff41be1292eff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9D6FF41BE1292EFF, GROUP_NAME, "count_rust_t_t_9d6ff41be1292eff")]
    #[bench::empty(args = (0usize), setup = setup_rust_9d6ff41be1292eff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d6ff41be1292eff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d6ff41be1292eff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d6ff41be1292eff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d6ff41be1292eff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d6ff41be1292eff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d6ff41be1292eff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d6ff41be1292eff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d6ff41be1292eff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d6ff41be1292eff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d6ff41be1292eff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d6ff41be1292eff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d6ff41be1292eff)]
    fn rust_9d6ff41be1292eff(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d6ff41be1292eff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d6ff41be1292eff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D6FF41BE1292EFF,
        GROUP_NAME,
        "count_rust_t_t_9d6ff41be1292eff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d6ff41be1292eff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d6ff41be1292eff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d6ff41be1292eff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d6ff41be1292eff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d6ff41be1292eff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d6ff41be1292eff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d6ff41be1292eff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d6ff41be1292eff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d6ff41be1292eff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d6ff41be1292eff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d6ff41be1292eff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d6ff41be1292eff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d6ff41be1292eff)]
    fn reference_9d6ff41be1292eff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d6ff41be1292eff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_777a5ddc4c44caac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_777A5DDC4C44CAAC,
        GROUP_NAME,
        "count_pcre_ref_path_x00_x00_777a5ddc4c44caac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_777a5ddc4c44caac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_777a5ddc4c44caac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_777a5ddc4c44caac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_777a5ddc4c44caac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_777a5ddc4c44caac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_777a5ddc4c44caac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_777a5ddc4c44caac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_777a5ddc4c44caac)]
    #[bench::space_run(args = (8usize), setup = setup_native_777a5ddc4c44caac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_777a5ddc4c44caac)]
    #[bench::alternating(args = (10usize), setup = setup_native_777a5ddc4c44caac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_777a5ddc4c44caac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_777a5ddc4c44caac)]
    fn native_777a5ddc4c44caac(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_777a5ddc4c44caac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_777a5ddc4c44caac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_777A5DDC4C44CAAC,
        GROUP_NAME,
        "count_rust_ref_path_x00_x00_777a5ddc4c44caac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_777a5ddc4c44caac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_777a5ddc4c44caac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_777a5ddc4c44caac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_777a5ddc4c44caac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_777a5ddc4c44caac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_777a5ddc4c44caac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_777a5ddc4c44caac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_777a5ddc4c44caac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_777a5ddc4c44caac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_777a5ddc4c44caac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_777a5ddc4c44caac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_777a5ddc4c44caac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_777a5ddc4c44caac)]
    fn rust_777a5ddc4c44caac(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_777a5ddc4c44caac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_777a5ddc4c44caac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_777A5DDC4C44CAAC,
        GROUP_NAME,
        "count_rust_ref_path_x00_x00_777a5ddc4c44caac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_777a5ddc4c44caac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_777a5ddc4c44caac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_777a5ddc4c44caac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_777a5ddc4c44caac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_777a5ddc4c44caac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_777a5ddc4c44caac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_777a5ddc4c44caac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_777a5ddc4c44caac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_777a5ddc4c44caac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_777a5ddc4c44caac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_777a5ddc4c44caac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_777a5ddc4c44caac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_777a5ddc4c44caac)]
    fn reference_777a5ddc4c44caac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_777a5ddc4c44caac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_229cfecd9d212118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_229CFECD9D212118,
        GROUP_NAME,
        "count_rust_a_ref_path_x00_229cfecd9d212118"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_229cfecd9d212118)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_229cfecd9d212118)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_229cfecd9d212118)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_229cfecd9d212118)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_229cfecd9d212118)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_229cfecd9d212118)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_229cfecd9d212118)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_229cfecd9d212118)]
    #[bench::space_run(args = (8usize), setup = setup_rust_229cfecd9d212118)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_229cfecd9d212118)]
    #[bench::alternating(args = (10usize), setup = setup_rust_229cfecd9d212118)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_229cfecd9d212118)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_229cfecd9d212118)]
    fn rust_229cfecd9d212118(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_229cfecd9d212118"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_229cfecd9d212118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_229CFECD9D212118,
        GROUP_NAME,
        "count_rust_a_ref_path_x00_229cfecd9d212118"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_229cfecd9d212118)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_229cfecd9d212118)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_229cfecd9d212118)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_229cfecd9d212118)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_229cfecd9d212118)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_229cfecd9d212118)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_229cfecd9d212118)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_229cfecd9d212118)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_229cfecd9d212118)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_229cfecd9d212118)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_229cfecd9d212118)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_229cfecd9d212118)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_229cfecd9d212118)]
    fn reference_229cfecd9d212118(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_229cfecd9d212118"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0eeda85822d2e2b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EEDA85822D2E2B6,
        GROUP_NAME,
        "count_pcre_s_major_s_0eeda85822d2e2b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0eeda85822d2e2b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0eeda85822d2e2b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0eeda85822d2e2b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0eeda85822d2e2b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0eeda85822d2e2b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0eeda85822d2e2b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0eeda85822d2e2b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0eeda85822d2e2b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_0eeda85822d2e2b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0eeda85822d2e2b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_0eeda85822d2e2b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0eeda85822d2e2b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0eeda85822d2e2b6)]
    fn native_0eeda85822d2e2b6(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0eeda85822d2e2b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0eeda85822d2e2b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EEDA85822D2E2B6,
        GROUP_NAME,
        "count_rust_s_major_s_0eeda85822d2e2b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0eeda85822d2e2b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0eeda85822d2e2b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0eeda85822d2e2b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0eeda85822d2e2b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0eeda85822d2e2b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0eeda85822d2e2b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0eeda85822d2e2b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0eeda85822d2e2b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0eeda85822d2e2b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0eeda85822d2e2b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0eeda85822d2e2b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0eeda85822d2e2b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0eeda85822d2e2b6)]
    fn rust_0eeda85822d2e2b6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0eeda85822d2e2b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0eeda85822d2e2b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EEDA85822D2E2B6,
        GROUP_NAME,
        "count_rust_s_major_s_0eeda85822d2e2b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0eeda85822d2e2b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0eeda85822d2e2b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0eeda85822d2e2b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0eeda85822d2e2b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0eeda85822d2e2b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0eeda85822d2e2b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0eeda85822d2e2b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0eeda85822d2e2b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0eeda85822d2e2b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0eeda85822d2e2b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0eeda85822d2e2b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0eeda85822d2e2b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0eeda85822d2e2b6)]
    fn reference_0eeda85822d2e2b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0eeda85822d2e2b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5948ed746d6b738a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5948ED746D6B738A,
        GROUP_NAME,
        "count_pcre_s_pre_s_5948ed746d6b738a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5948ed746d6b738a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5948ed746d6b738a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5948ed746d6b738a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5948ed746d6b738a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5948ed746d6b738a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5948ed746d6b738a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5948ed746d6b738a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5948ed746d6b738a)]
    #[bench::space_run(args = (8usize), setup = setup_native_5948ed746d6b738a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5948ed746d6b738a)]
    #[bench::alternating(args = (10usize), setup = setup_native_5948ed746d6b738a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5948ed746d6b738a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5948ed746d6b738a)]
    fn native_5948ed746d6b738a(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5948ed746d6b738a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5948ed746d6b738a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5948ED746D6B738A,
        GROUP_NAME,
        "count_rust_s_pre_s_5948ed746d6b738a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5948ed746d6b738a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5948ed746d6b738a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5948ed746d6b738a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5948ed746d6b738a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5948ed746d6b738a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5948ed746d6b738a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5948ed746d6b738a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5948ed746d6b738a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5948ed746d6b738a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5948ed746d6b738a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5948ed746d6b738a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5948ed746d6b738a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5948ed746d6b738a)]
    fn rust_5948ed746d6b738a(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5948ed746d6b738a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5948ed746d6b738a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5948ED746D6B738A,
        GROUP_NAME,
        "count_rust_s_pre_s_5948ed746d6b738a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5948ed746d6b738a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5948ed746d6b738a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5948ed746d6b738a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5948ed746d6b738a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5948ed746d6b738a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5948ed746d6b738a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5948ed746d6b738a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5948ed746d6b738a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5948ed746d6b738a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5948ed746d6b738a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5948ed746d6b738a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5948ed746d6b738a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5948ed746d6b738a)]
    fn reference_5948ed746d6b738a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5948ed746d6b738a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c69ce092846d9e22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C69CE092846D9E22,
        GROUP_NAME,
        "count_pcre_s_minor_s_c69ce092846d9e22"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c69ce092846d9e22)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c69ce092846d9e22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c69ce092846d9e22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c69ce092846d9e22)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c69ce092846d9e22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c69ce092846d9e22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c69ce092846d9e22)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c69ce092846d9e22)]
    #[bench::space_run(args = (8usize), setup = setup_native_c69ce092846d9e22)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c69ce092846d9e22)]
    #[bench::alternating(args = (10usize), setup = setup_native_c69ce092846d9e22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c69ce092846d9e22)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c69ce092846d9e22)]
    fn native_c69ce092846d9e22(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c69ce092846d9e22"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c69ce092846d9e22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C69CE092846D9E22,
        GROUP_NAME,
        "count_rust_s_minor_s_c69ce092846d9e22"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c69ce092846d9e22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c69ce092846d9e22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c69ce092846d9e22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c69ce092846d9e22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c69ce092846d9e22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c69ce092846d9e22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c69ce092846d9e22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c69ce092846d9e22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c69ce092846d9e22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c69ce092846d9e22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c69ce092846d9e22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c69ce092846d9e22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c69ce092846d9e22)]
    fn rust_c69ce092846d9e22(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c69ce092846d9e22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c69ce092846d9e22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C69CE092846D9E22,
        GROUP_NAME,
        "count_rust_s_minor_s_c69ce092846d9e22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c69ce092846d9e22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c69ce092846d9e22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c69ce092846d9e22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c69ce092846d9e22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c69ce092846d9e22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c69ce092846d9e22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c69ce092846d9e22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c69ce092846d9e22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c69ce092846d9e22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c69ce092846d9e22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c69ce092846d9e22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c69ce092846d9e22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c69ce092846d9e22)]
    fn reference_c69ce092846d9e22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c69ce092846d9e22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dfdbd89dd3683fb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DFDBD89DD3683FB9,
        GROUP_NAME,
        "count_pcre_s_tiny_s_dfdbd89dd3683fb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dfdbd89dd3683fb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dfdbd89dd3683fb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dfdbd89dd3683fb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dfdbd89dd3683fb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dfdbd89dd3683fb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dfdbd89dd3683fb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dfdbd89dd3683fb9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dfdbd89dd3683fb9)]
    #[bench::space_run(args = (8usize), setup = setup_native_dfdbd89dd3683fb9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dfdbd89dd3683fb9)]
    #[bench::alternating(args = (10usize), setup = setup_native_dfdbd89dd3683fb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dfdbd89dd3683fb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dfdbd89dd3683fb9)]
    fn native_dfdbd89dd3683fb9(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dfdbd89dd3683fb9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfdbd89dd3683fb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFDBD89DD3683FB9,
        GROUP_NAME,
        "count_rust_s_tiny_s_dfdbd89dd3683fb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfdbd89dd3683fb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfdbd89dd3683fb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfdbd89dd3683fb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfdbd89dd3683fb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfdbd89dd3683fb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfdbd89dd3683fb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfdbd89dd3683fb9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfdbd89dd3683fb9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfdbd89dd3683fb9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfdbd89dd3683fb9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfdbd89dd3683fb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfdbd89dd3683fb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfdbd89dd3683fb9)]
    fn rust_dfdbd89dd3683fb9(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfdbd89dd3683fb9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfdbd89dd3683fb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFDBD89DD3683FB9,
        GROUP_NAME,
        "count_rust_s_tiny_s_dfdbd89dd3683fb9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfdbd89dd3683fb9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfdbd89dd3683fb9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfdbd89dd3683fb9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfdbd89dd3683fb9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfdbd89dd3683fb9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfdbd89dd3683fb9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfdbd89dd3683fb9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfdbd89dd3683fb9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfdbd89dd3683fb9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfdbd89dd3683fb9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfdbd89dd3683fb9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfdbd89dd3683fb9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfdbd89dd3683fb9)]
    fn reference_dfdbd89dd3683fb9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfdbd89dd3683fb9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e8d0974011033016(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E8D0974011033016,
        GROUP_NAME,
        "count_pcre_endci_e8d0974011033016"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e8d0974011033016)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e8d0974011033016)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e8d0974011033016)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e8d0974011033016)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e8d0974011033016)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e8d0974011033016)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e8d0974011033016)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e8d0974011033016)]
    #[bench::space_run(args = (8usize), setup = setup_native_e8d0974011033016)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e8d0974011033016)]
    #[bench::alternating(args = (10usize), setup = setup_native_e8d0974011033016)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e8d0974011033016)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e8d0974011033016)]
    fn native_e8d0974011033016(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e8d0974011033016"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8d0974011033016(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E8D0974011033016, GROUP_NAME, "count_rust_endci_e8d0974011033016")]
    #[bench::empty(args = (0usize), setup = setup_rust_e8d0974011033016)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8d0974011033016)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8d0974011033016)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8d0974011033016)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8d0974011033016)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8d0974011033016)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8d0974011033016)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8d0974011033016)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8d0974011033016)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8d0974011033016)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8d0974011033016)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8d0974011033016)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8d0974011033016)]
    fn rust_e8d0974011033016(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8d0974011033016"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8d0974011033016(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8D0974011033016,
        GROUP_NAME,
        "count_rust_endci_e8d0974011033016"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8d0974011033016)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8d0974011033016)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8d0974011033016)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8d0974011033016)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8d0974011033016)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8d0974011033016)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8d0974011033016)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8d0974011033016)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8d0974011033016)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8d0974011033016)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8d0974011033016)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8d0974011033016)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8d0974011033016)]
    fn reference_e8d0974011033016(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8d0974011033016"
        );
        std::hint::black_box(result)
    }
    fn setup_native_26f1f6d2364e5e33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_26F1F6D2364E5E33,
        GROUP_NAME,
        "count_pcre_settings_26f1f6d2364e5e33"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_26f1f6d2364e5e33)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_26f1f6d2364e5e33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_26f1f6d2364e5e33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_26f1f6d2364e5e33)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_26f1f6d2364e5e33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_26f1f6d2364e5e33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_26f1f6d2364e5e33)]
    #[bench::zero_run(args = (7usize), setup = setup_native_26f1f6d2364e5e33)]
    #[bench::space_run(args = (8usize), setup = setup_native_26f1f6d2364e5e33)]
    #[bench::newline_run(args = (9usize), setup = setup_native_26f1f6d2364e5e33)]
    #[bench::alternating(args = (10usize), setup = setup_native_26f1f6d2364e5e33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_26f1f6d2364e5e33)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_26f1f6d2364e5e33)]
    fn native_26f1f6d2364e5e33(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_26f1f6d2364e5e33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26f1f6d2364e5e33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26F1F6D2364E5E33,
        GROUP_NAME,
        "count_rust_settings_26f1f6d2364e5e33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26f1f6d2364e5e33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26f1f6d2364e5e33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26f1f6d2364e5e33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26f1f6d2364e5e33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26f1f6d2364e5e33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26f1f6d2364e5e33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26f1f6d2364e5e33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26f1f6d2364e5e33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26f1f6d2364e5e33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26f1f6d2364e5e33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26f1f6d2364e5e33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26f1f6d2364e5e33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26f1f6d2364e5e33)]
    fn rust_26f1f6d2364e5e33(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26f1f6d2364e5e33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26f1f6d2364e5e33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26F1F6D2364E5E33,
        GROUP_NAME,
        "count_rust_settings_26f1f6d2364e5e33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26f1f6d2364e5e33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26f1f6d2364e5e33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26f1f6d2364e5e33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26f1f6d2364e5e33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26f1f6d2364e5e33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26f1f6d2364e5e33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26f1f6d2364e5e33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26f1f6d2364e5e33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26f1f6d2364e5e33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26f1f6d2364e5e33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26f1f6d2364e5e33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26f1f6d2364e5e33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26f1f6d2364e5e33)]
    fn reference_26f1f6d2364e5e33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26f1f6d2364e5e33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cece37a32f3a6648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_CECE37A32F3A6648, GROUP_NAME, "count_pcre_s_cece37a32f3a6648")]
    #[bench::empty(args = (0usize), setup = setup_native_cece37a32f3a6648)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cece37a32f3a6648)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cece37a32f3a6648)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cece37a32f3a6648)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cece37a32f3a6648)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cece37a32f3a6648)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cece37a32f3a6648)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cece37a32f3a6648)]
    #[bench::space_run(args = (8usize), setup = setup_native_cece37a32f3a6648)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cece37a32f3a6648)]
    #[bench::alternating(args = (10usize), setup = setup_native_cece37a32f3a6648)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cece37a32f3a6648)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cece37a32f3a6648)]
    fn native_cece37a32f3a6648(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cece37a32f3a6648"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cece37a32f3a6648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CECE37A32F3A6648, GROUP_NAME, "count_rust_s_cece37a32f3a6648")]
    #[bench::empty(args = (0usize), setup = setup_rust_cece37a32f3a6648)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cece37a32f3a6648)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cece37a32f3a6648)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cece37a32f3a6648)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cece37a32f3a6648)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cece37a32f3a6648)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cece37a32f3a6648)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cece37a32f3a6648)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cece37a32f3a6648)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cece37a32f3a6648)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cece37a32f3a6648)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cece37a32f3a6648)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cece37a32f3a6648)]
    fn rust_cece37a32f3a6648(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cece37a32f3a6648"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cece37a32f3a6648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CECE37A32F3A6648,
        GROUP_NAME,
        "count_rust_s_cece37a32f3a6648"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cece37a32f3a6648)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cece37a32f3a6648)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cece37a32f3a6648)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cece37a32f3a6648)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cece37a32f3a6648)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cece37a32f3a6648)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cece37a32f3a6648)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cece37a32f3a6648)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cece37a32f3a6648)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cece37a32f3a6648)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cece37a32f3a6648)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cece37a32f3a6648)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cece37a32f3a6648)]
    fn reference_cece37a32f3a6648(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cece37a32f3a6648"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e57db03a5836bbc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E57DB03A5836BBC6, GROUP_NAME, "count_pcre_0_9_e57db03a5836bbc6")]
    #[bench::empty(args = (0usize), setup = setup_native_e57db03a5836bbc6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e57db03a5836bbc6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e57db03a5836bbc6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e57db03a5836bbc6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e57db03a5836bbc6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e57db03a5836bbc6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e57db03a5836bbc6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e57db03a5836bbc6)]
    #[bench::space_run(args = (8usize), setup = setup_native_e57db03a5836bbc6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e57db03a5836bbc6)]
    #[bench::alternating(args = (10usize), setup = setup_native_e57db03a5836bbc6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e57db03a5836bbc6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e57db03a5836bbc6)]
    fn native_e57db03a5836bbc6(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e57db03a5836bbc6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e57db03a5836bbc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E57DB03A5836BBC6, GROUP_NAME, "count_rust_0_9_e57db03a5836bbc6")]
    #[bench::empty(args = (0usize), setup = setup_rust_e57db03a5836bbc6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e57db03a5836bbc6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e57db03a5836bbc6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e57db03a5836bbc6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e57db03a5836bbc6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e57db03a5836bbc6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e57db03a5836bbc6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e57db03a5836bbc6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e57db03a5836bbc6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e57db03a5836bbc6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e57db03a5836bbc6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e57db03a5836bbc6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e57db03a5836bbc6)]
    fn rust_e57db03a5836bbc6(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e57db03a5836bbc6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e57db03a5836bbc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E57DB03A5836BBC6,
        GROUP_NAME,
        "count_rust_0_9_e57db03a5836bbc6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e57db03a5836bbc6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e57db03a5836bbc6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e57db03a5836bbc6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e57db03a5836bbc6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e57db03a5836bbc6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e57db03a5836bbc6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e57db03a5836bbc6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e57db03a5836bbc6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e57db03a5836bbc6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e57db03a5836bbc6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e57db03a5836bbc6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e57db03a5836bbc6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e57db03a5836bbc6)]
    fn reference_e57db03a5836bbc6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e57db03a5836bbc6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_768bbce3caf7d6b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_768BBCE3CAF7D6B3,
        GROUP_NAME,
        "count_pcre_pattern_768bbce3caf7d6b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_768bbce3caf7d6b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_768bbce3caf7d6b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_768bbce3caf7d6b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_768bbce3caf7d6b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_768bbce3caf7d6b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_768bbce3caf7d6b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_768bbce3caf7d6b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_768bbce3caf7d6b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_768bbce3caf7d6b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_768bbce3caf7d6b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_768bbce3caf7d6b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_768bbce3caf7d6b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_768bbce3caf7d6b3)]
    fn native_768bbce3caf7d6b3(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_768bbce3caf7d6b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_768bbce3caf7d6b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_768BBCE3CAF7D6B3,
        GROUP_NAME,
        "count_rust_pattern_768bbce3caf7d6b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_768bbce3caf7d6b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_768bbce3caf7d6b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_768bbce3caf7d6b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_768bbce3caf7d6b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_768bbce3caf7d6b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_768bbce3caf7d6b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_768bbce3caf7d6b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_768bbce3caf7d6b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_768bbce3caf7d6b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_768bbce3caf7d6b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_768bbce3caf7d6b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_768bbce3caf7d6b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_768bbce3caf7d6b3)]
    fn rust_768bbce3caf7d6b3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_768bbce3caf7d6b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_768bbce3caf7d6b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_768BBCE3CAF7D6B3,
        GROUP_NAME,
        "count_rust_pattern_768bbce3caf7d6b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_768bbce3caf7d6b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_768bbce3caf7d6b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_768bbce3caf7d6b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_768bbce3caf7d6b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_768bbce3caf7d6b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_768bbce3caf7d6b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_768bbce3caf7d6b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_768bbce3caf7d6b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_768bbce3caf7d6b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_768bbce3caf7d6b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_768bbce3caf7d6b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_768bbce3caf7d6b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_768bbce3caf7d6b3)]
    fn reference_768bbce3caf7d6b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_768bbce3caf7d6b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8a72bef63fa2318(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8A72BEF63FA2318,
        GROUP_NAME,
        "count_pcre_start_end_n_a8a72bef63fa2318"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8a72bef63fa2318)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8a72bef63fa2318)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8a72bef63fa2318)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8a72bef63fa2318)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8a72bef63fa2318)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8a72bef63fa2318)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8a72bef63fa2318)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8a72bef63fa2318)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8a72bef63fa2318)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8a72bef63fa2318)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8a72bef63fa2318)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8a72bef63fa2318)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8a72bef63fa2318)]
    fn native_a8a72bef63fa2318(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8a72bef63fa2318"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8a72bef63fa2318(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8A72BEF63FA2318,
        GROUP_NAME,
        "count_rust_start_end_n_a8a72bef63fa2318"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8a72bef63fa2318)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8a72bef63fa2318)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8a72bef63fa2318)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8a72bef63fa2318)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8a72bef63fa2318)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8a72bef63fa2318)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8a72bef63fa2318)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8a72bef63fa2318)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8a72bef63fa2318)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8a72bef63fa2318)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8a72bef63fa2318)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8a72bef63fa2318)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8a72bef63fa2318)]
    fn rust_a8a72bef63fa2318(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8a72bef63fa2318"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8a72bef63fa2318(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8A72BEF63FA2318,
        GROUP_NAME,
        "count_rust_start_end_n_a8a72bef63fa2318"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8a72bef63fa2318)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8a72bef63fa2318)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8a72bef63fa2318)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8a72bef63fa2318)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8a72bef63fa2318)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8a72bef63fa2318)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8a72bef63fa2318)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8a72bef63fa2318)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8a72bef63fa2318)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8a72bef63fa2318)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8a72bef63fa2318)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8a72bef63fa2318)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8a72bef63fa2318)]
    fn reference_a8a72bef63fa2318(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8a72bef63fa2318"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10cf1900e21d5a46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10CF1900E21D5A46,
        GROUP_NAME,
        "count_pcre_d_d_d_d_10cf1900e21d5a46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10cf1900e21d5a46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10cf1900e21d5a46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10cf1900e21d5a46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10cf1900e21d5a46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10cf1900e21d5a46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10cf1900e21d5a46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10cf1900e21d5a46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10cf1900e21d5a46)]
    #[bench::space_run(args = (8usize), setup = setup_native_10cf1900e21d5a46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10cf1900e21d5a46)]
    #[bench::alternating(args = (10usize), setup = setup_native_10cf1900e21d5a46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10cf1900e21d5a46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10cf1900e21d5a46)]
    fn native_10cf1900e21d5a46(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10cf1900e21d5a46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10cf1900e21d5a46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10CF1900E21D5A46,
        GROUP_NAME,
        "count_rust_d_d_d_d_10cf1900e21d5a46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10cf1900e21d5a46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10cf1900e21d5a46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10cf1900e21d5a46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10cf1900e21d5a46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10cf1900e21d5a46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10cf1900e21d5a46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10cf1900e21d5a46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10cf1900e21d5a46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10cf1900e21d5a46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10cf1900e21d5a46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10cf1900e21d5a46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10cf1900e21d5a46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10cf1900e21d5a46)]
    fn rust_10cf1900e21d5a46(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10cf1900e21d5a46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10cf1900e21d5a46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10CF1900E21D5A46,
        GROUP_NAME,
        "count_rust_d_d_d_d_10cf1900e21d5a46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10cf1900e21d5a46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10cf1900e21d5a46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10cf1900e21d5a46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10cf1900e21d5a46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10cf1900e21d5a46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10cf1900e21d5a46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10cf1900e21d5a46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10cf1900e21d5a46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10cf1900e21d5a46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10cf1900e21d5a46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10cf1900e21d5a46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10cf1900e21d5a46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10cf1900e21d5a46)]
    fn reference_10cf1900e21d5a46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10cf1900e21d5a46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92686175c9c8e583(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92686175C9C8E583,
        GROUP_NAME,
        "count_pcre_ibrowser_mini_d_d_92686175c9c8e583"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92686175c9c8e583)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92686175c9c8e583)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92686175c9c8e583)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92686175c9c8e583)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92686175c9c8e583)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92686175c9c8e583)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92686175c9c8e583)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92686175c9c8e583)]
    #[bench::space_run(args = (8usize), setup = setup_native_92686175c9c8e583)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92686175c9c8e583)]
    #[bench::alternating(args = (10usize), setup = setup_native_92686175c9c8e583)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92686175c9c8e583)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92686175c9c8e583)]
    fn native_92686175c9c8e583(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92686175c9c8e583"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92686175c9c8e583(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92686175C9C8E583,
        GROUP_NAME,
        "count_rust_ibrowser_mini_d_d_92686175c9c8e583"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92686175c9c8e583)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92686175c9c8e583)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92686175c9c8e583)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92686175c9c8e583)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92686175c9c8e583)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92686175c9c8e583)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92686175c9c8e583)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92686175c9c8e583)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92686175c9c8e583)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92686175c9c8e583)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92686175c9c8e583)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92686175c9c8e583)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92686175c9c8e583)]
    fn rust_92686175c9c8e583(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92686175c9c8e583"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92686175c9c8e583(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92686175C9C8E583,
        GROUP_NAME,
        "count_rust_ibrowser_mini_d_d_92686175c9c8e583"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92686175c9c8e583)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92686175c9c8e583)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92686175c9c8e583)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92686175c9c8e583)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92686175c9c8e583)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92686175c9c8e583)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92686175c9c8e583)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92686175c9c8e583)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92686175c9c8e583)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92686175c9c8e583)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92686175c9c8e583)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92686175c9c8e583)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92686175c9c8e583)]
    fn reference_92686175c9c8e583(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92686175c9c8e583"
        );
        std::hint::black_box(result)
    }
    fn setup_native_388136deb3e1f584(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_388136DEB3E1F584,
        GROUP_NAME,
        "count_pcre_ureq_d_d_d_388136deb3e1f584"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_388136deb3e1f584)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_388136deb3e1f584)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_388136deb3e1f584)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_388136deb3e1f584)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_388136deb3e1f584)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_388136deb3e1f584)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_388136deb3e1f584)]
    #[bench::zero_run(args = (7usize), setup = setup_native_388136deb3e1f584)]
    #[bench::space_run(args = (8usize), setup = setup_native_388136deb3e1f584)]
    #[bench::newline_run(args = (9usize), setup = setup_native_388136deb3e1f584)]
    #[bench::alternating(args = (10usize), setup = setup_native_388136deb3e1f584)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_388136deb3e1f584)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_388136deb3e1f584)]
    fn native_388136deb3e1f584(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_388136deb3e1f584"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_388136deb3e1f584(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_388136DEB3E1F584,
        GROUP_NAME,
        "count_rust_ureq_d_d_d_388136deb3e1f584"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_388136deb3e1f584)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_388136deb3e1f584)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_388136deb3e1f584)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_388136deb3e1f584)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_388136deb3e1f584)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_388136deb3e1f584)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_388136deb3e1f584)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_388136deb3e1f584)]
    #[bench::space_run(args = (8usize), setup = setup_rust_388136deb3e1f584)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_388136deb3e1f584)]
    #[bench::alternating(args = (10usize), setup = setup_rust_388136deb3e1f584)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_388136deb3e1f584)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_388136deb3e1f584)]
    fn rust_388136deb3e1f584(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_388136deb3e1f584"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_388136deb3e1f584(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_388136DEB3E1F584,
        GROUP_NAME,
        "count_rust_ureq_d_d_d_388136deb3e1f584"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_388136deb3e1f584)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_388136deb3e1f584)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_388136deb3e1f584)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_388136deb3e1f584)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_388136deb3e1f584)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_388136deb3e1f584)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_388136deb3e1f584)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_388136deb3e1f584)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_388136deb3e1f584)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_388136deb3e1f584)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_388136deb3e1f584)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_388136deb3e1f584)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_388136deb3e1f584)]
    fn reference_388136deb3e1f584(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_388136deb3e1f584"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e34fdadf6501baa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E34FDADF6501BAA6,
        GROUP_NAME,
        "count_pcre_luminary_stage_d_cfnetwork_e34fdadf6501baa6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e34fdadf6501baa6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e34fdadf6501baa6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e34fdadf6501baa6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e34fdadf6501baa6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e34fdadf6501baa6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e34fdadf6501baa6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e34fdadf6501baa6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e34fdadf6501baa6)]
    #[bench::space_run(args = (8usize), setup = setup_native_e34fdadf6501baa6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e34fdadf6501baa6)]
    #[bench::alternating(args = (10usize), setup = setup_native_e34fdadf6501baa6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e34fdadf6501baa6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e34fdadf6501baa6)]
    fn native_e34fdadf6501baa6(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e34fdadf6501baa6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e34fdadf6501baa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E34FDADF6501BAA6,
        GROUP_NAME,
        "count_rust_luminary_stage_d_cfnetwork_e34fdadf6501baa6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e34fdadf6501baa6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e34fdadf6501baa6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e34fdadf6501baa6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e34fdadf6501baa6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e34fdadf6501baa6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e34fdadf6501baa6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e34fdadf6501baa6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e34fdadf6501baa6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e34fdadf6501baa6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e34fdadf6501baa6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e34fdadf6501baa6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e34fdadf6501baa6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e34fdadf6501baa6)]
    fn rust_e34fdadf6501baa6(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e34fdadf6501baa6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e34fdadf6501baa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E34FDADF6501BAA6,
        GROUP_NAME,
        "count_rust_luminary_stage_d_cfnetwork_e34fdadf6501baa6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e34fdadf6501baa6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e34fdadf6501baa6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e34fdadf6501baa6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e34fdadf6501baa6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e34fdadf6501baa6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e34fdadf6501baa6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e34fdadf6501baa6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e34fdadf6501baa6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e34fdadf6501baa6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e34fdadf6501baa6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e34fdadf6501baa6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e34fdadf6501baa6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e34fdadf6501baa6)]
    fn reference_e34fdadf6501baa6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e34fdadf6501baa6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a09c290eec96251(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A09C290EEC96251,
        GROUP_NAME,
        "count_pcre_go_cli_s_d_1a09c290eec96251"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a09c290eec96251)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a09c290eec96251)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a09c290eec96251)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a09c290eec96251)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a09c290eec96251)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a09c290eec96251)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a09c290eec96251)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a09c290eec96251)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a09c290eec96251)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a09c290eec96251)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a09c290eec96251)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a09c290eec96251)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a09c290eec96251)]
    fn native_1a09c290eec96251(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a09c290eec96251"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a09c290eec96251(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A09C290EEC96251,
        GROUP_NAME,
        "count_rust_go_cli_s_d_1a09c290eec96251"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a09c290eec96251)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a09c290eec96251)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a09c290eec96251)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a09c290eec96251)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a09c290eec96251)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a09c290eec96251)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a09c290eec96251)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a09c290eec96251)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a09c290eec96251)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a09c290eec96251)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a09c290eec96251)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a09c290eec96251)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a09c290eec96251)]
    fn rust_1a09c290eec96251(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a09c290eec96251"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a09c290eec96251(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A09C290EEC96251,
        GROUP_NAME,
        "count_rust_go_cli_s_d_1a09c290eec96251"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a09c290eec96251)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a09c290eec96251)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a09c290eec96251)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a09c290eec96251)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a09c290eec96251)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a09c290eec96251)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a09c290eec96251)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a09c290eec96251)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a09c290eec96251)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a09c290eec96251)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a09c290eec96251)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a09c290eec96251)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a09c290eec96251)]
    fn reference_1a09c290eec96251(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a09c290eec96251"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2073593636efe1e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2073593636EFE1E8,
        GROUP_NAME,
        "count_pcre_rclone_v_d_d_2073593636efe1e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2073593636efe1e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2073593636efe1e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2073593636efe1e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2073593636efe1e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2073593636efe1e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2073593636efe1e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2073593636efe1e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2073593636efe1e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_2073593636efe1e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2073593636efe1e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_2073593636efe1e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2073593636efe1e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2073593636efe1e8)]
    fn native_2073593636efe1e8(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2073593636efe1e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2073593636efe1e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2073593636EFE1E8,
        GROUP_NAME,
        "count_rust_rclone_v_d_d_2073593636efe1e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2073593636efe1e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2073593636efe1e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2073593636efe1e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2073593636efe1e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2073593636efe1e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2073593636efe1e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2073593636efe1e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2073593636efe1e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2073593636efe1e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2073593636efe1e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2073593636efe1e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2073593636efe1e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2073593636efe1e8)]
    fn rust_2073593636efe1e8(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2073593636efe1e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2073593636efe1e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2073593636EFE1E8,
        GROUP_NAME,
        "count_rust_rclone_v_d_d_2073593636efe1e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2073593636efe1e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2073593636efe1e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2073593636efe1e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2073593636efe1e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2073593636efe1e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2073593636efe1e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2073593636efe1e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2073593636efe1e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2073593636efe1e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2073593636efe1e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2073593636efe1e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2073593636efe1e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2073593636efe1e8)]
    fn reference_2073593636efe1e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2073593636efe1e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65dd7be6bb041643(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65DD7BE6BB041643,
        GROUP_NAME,
        "count_pcre_roku_dvp_d_d_65dd7be6bb041643"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65dd7be6bb041643)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65dd7be6bb041643)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65dd7be6bb041643)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65dd7be6bb041643)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65dd7be6bb041643)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65dd7be6bb041643)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65dd7be6bb041643)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65dd7be6bb041643)]
    #[bench::space_run(args = (8usize), setup = setup_native_65dd7be6bb041643)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65dd7be6bb041643)]
    #[bench::alternating(args = (10usize), setup = setup_native_65dd7be6bb041643)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65dd7be6bb041643)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65dd7be6bb041643)]
    fn native_65dd7be6bb041643(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65dd7be6bb041643"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65dd7be6bb041643(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_65DD7BE6BB041643,
        GROUP_NAME,
        "count_rust_roku_dvp_d_d_65dd7be6bb041643"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_65dd7be6bb041643)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65dd7be6bb041643)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65dd7be6bb041643)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65dd7be6bb041643)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65dd7be6bb041643)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65dd7be6bb041643)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65dd7be6bb041643)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65dd7be6bb041643)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65dd7be6bb041643)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65dd7be6bb041643)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65dd7be6bb041643)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65dd7be6bb041643)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65dd7be6bb041643)]
    fn rust_65dd7be6bb041643(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65dd7be6bb041643"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65dd7be6bb041643(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65DD7BE6BB041643,
        GROUP_NAME,
        "count_rust_roku_dvp_d_d_65dd7be6bb041643"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65dd7be6bb041643)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65dd7be6bb041643)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65dd7be6bb041643)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65dd7be6bb041643)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65dd7be6bb041643)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65dd7be6bb041643)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65dd7be6bb041643)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65dd7be6bb041643)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65dd7be6bb041643)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65dd7be6bb041643)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65dd7be6bb041643)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65dd7be6bb041643)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65dd7be6bb041643)]
    fn reference_65dd7be6bb041643(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65dd7be6bb041643"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d09643cd25f905ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D09643CD25F905AD,
        GROUP_NAME,
        "count_pcre_http_rb_d_d_d09643cd25f905ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d09643cd25f905ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d09643cd25f905ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d09643cd25f905ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d09643cd25f905ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d09643cd25f905ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d09643cd25f905ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d09643cd25f905ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d09643cd25f905ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_d09643cd25f905ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d09643cd25f905ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_d09643cd25f905ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d09643cd25f905ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d09643cd25f905ad)]
    fn native_d09643cd25f905ad(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d09643cd25f905ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d09643cd25f905ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D09643CD25F905AD,
        GROUP_NAME,
        "count_rust_http_rb_d_d_d09643cd25f905ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d09643cd25f905ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d09643cd25f905ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d09643cd25f905ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d09643cd25f905ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d09643cd25f905ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d09643cd25f905ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d09643cd25f905ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d09643cd25f905ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d09643cd25f905ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d09643cd25f905ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d09643cd25f905ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d09643cd25f905ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d09643cd25f905ad)]
    fn rust_d09643cd25f905ad(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d09643cd25f905ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d09643cd25f905ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D09643CD25F905AD,
        GROUP_NAME,
        "count_rust_http_rb_d_d_d09643cd25f905ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d09643cd25f905ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d09643cd25f905ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d09643cd25f905ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d09643cd25f905ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d09643cd25f905ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d09643cd25f905ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d09643cd25f905ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d09643cd25f905ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d09643cd25f905ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d09643cd25f905ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d09643cd25f905ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d09643cd25f905ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d09643cd25f905ad)]
    fn reference_d09643cd25f905ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d09643cd25f905ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f2ec1d3919c1075c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F2EC1D3919C1075C,
        GROUP_NAME,
        "count_pcre_guzzlehttp_d_d_d_f2ec1d3919c1075c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f2ec1d3919c1075c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f2ec1d3919c1075c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f2ec1d3919c1075c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f2ec1d3919c1075c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f2ec1d3919c1075c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f2ec1d3919c1075c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f2ec1d3919c1075c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f2ec1d3919c1075c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f2ec1d3919c1075c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f2ec1d3919c1075c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f2ec1d3919c1075c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f2ec1d3919c1075c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f2ec1d3919c1075c)]
    fn native_f2ec1d3919c1075c(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f2ec1d3919c1075c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2ec1d3919c1075c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2EC1D3919C1075C,
        GROUP_NAME,
        "count_rust_guzzlehttp_d_d_d_f2ec1d3919c1075c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2ec1d3919c1075c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2ec1d3919c1075c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2ec1d3919c1075c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2ec1d3919c1075c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2ec1d3919c1075c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2ec1d3919c1075c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2ec1d3919c1075c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2ec1d3919c1075c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2ec1d3919c1075c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2ec1d3919c1075c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2ec1d3919c1075c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2ec1d3919c1075c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2ec1d3919c1075c)]
    fn rust_f2ec1d3919c1075c(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2ec1d3919c1075c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2ec1d3919c1075c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2EC1D3919C1075C,
        GROUP_NAME,
        "count_rust_guzzlehttp_d_d_d_f2ec1d3919c1075c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2ec1d3919c1075c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2ec1d3919c1075c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2ec1d3919c1075c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2ec1d3919c1075c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2ec1d3919c1075c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2ec1d3919c1075c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2ec1d3919c1075c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2ec1d3919c1075c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2ec1d3919c1075c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2ec1d3919c1075c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2ec1d3919c1075c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2ec1d3919c1075c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2ec1d3919c1075c)]
    fn reference_f2ec1d3919c1075c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2ec1d3919c1075c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7749de41a9c29863(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7749DE41A9C29863,
        GROUP_NAME,
        "count_pcre_rusoto_d_d_d_7749de41a9c29863"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7749de41a9c29863)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7749de41a9c29863)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7749de41a9c29863)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7749de41a9c29863)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7749de41a9c29863)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7749de41a9c29863)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7749de41a9c29863)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7749de41a9c29863)]
    #[bench::space_run(args = (8usize), setup = setup_native_7749de41a9c29863)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7749de41a9c29863)]
    #[bench::alternating(args = (10usize), setup = setup_native_7749de41a9c29863)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7749de41a9c29863)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7749de41a9c29863)]
    fn native_7749de41a9c29863(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7749de41a9c29863"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7749de41a9c29863(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7749DE41A9C29863,
        GROUP_NAME,
        "count_rust_rusoto_d_d_d_7749de41a9c29863"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7749de41a9c29863)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7749de41a9c29863)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7749de41a9c29863)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7749de41a9c29863)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7749de41a9c29863)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7749de41a9c29863)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7749de41a9c29863)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7749de41a9c29863)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7749de41a9c29863)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7749de41a9c29863)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7749de41a9c29863)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7749de41a9c29863)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7749de41a9c29863)]
    fn rust_7749de41a9c29863(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7749de41a9c29863"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7749de41a9c29863(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7749DE41A9C29863,
        GROUP_NAME,
        "count_rust_rusoto_d_d_d_7749de41a9c29863"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7749de41a9c29863)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7749de41a9c29863)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7749de41a9c29863)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7749de41a9c29863)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7749de41a9c29863)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7749de41a9c29863)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7749de41a9c29863)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7749de41a9c29863)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7749de41a9c29863)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7749de41a9c29863)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7749de41a9c29863)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7749de41a9c29863)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7749de41a9c29863)]
    fn reference_7749de41a9c29863(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7749de41a9c29863"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b076018bf873c7d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B076018BF873C7D4,
        GROUP_NAME,
        "count_pcre_sap_leonardo_iot_sdk_b076018bf873c7d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b076018bf873c7d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b076018bf873c7d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b076018bf873c7d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b076018bf873c7d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b076018bf873c7d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b076018bf873c7d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b076018bf873c7d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b076018bf873c7d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_b076018bf873c7d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b076018bf873c7d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_b076018bf873c7d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b076018bf873c7d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b076018bf873c7d4)]
    fn native_b076018bf873c7d4(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b076018bf873c7d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b076018bf873c7d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B076018BF873C7D4,
        GROUP_NAME,
        "count_rust_sap_leonardo_iot_sdk_b076018bf873c7d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b076018bf873c7d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b076018bf873c7d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b076018bf873c7d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b076018bf873c7d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b076018bf873c7d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b076018bf873c7d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b076018bf873c7d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b076018bf873c7d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b076018bf873c7d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b076018bf873c7d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b076018bf873c7d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b076018bf873c7d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b076018bf873c7d4)]
    fn rust_b076018bf873c7d4(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b076018bf873c7d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b076018bf873c7d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B076018BF873C7D4,
        GROUP_NAME,
        "count_rust_sap_leonardo_iot_sdk_b076018bf873c7d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b076018bf873c7d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b076018bf873c7d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b076018bf873c7d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b076018bf873c7d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b076018bf873c7d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b076018bf873c7d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b076018bf873c7d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b076018bf873c7d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b076018bf873c7d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b076018bf873c7d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b076018bf873c7d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b076018bf873c7d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b076018bf873c7d4)]
    fn reference_b076018bf873c7d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b076018bf873c7d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e82ac89272058f50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E82AC89272058F50,
        GROUP_NAME,
        "count_pcre_surveyon_d_d_d_e82ac89272058f50"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e82ac89272058f50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e82ac89272058f50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e82ac89272058f50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e82ac89272058f50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e82ac89272058f50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e82ac89272058f50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e82ac89272058f50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e82ac89272058f50)]
    #[bench::space_run(args = (8usize), setup = setup_native_e82ac89272058f50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e82ac89272058f50)]
    #[bench::alternating(args = (10usize), setup = setup_native_e82ac89272058f50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e82ac89272058f50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e82ac89272058f50)]
    fn native_e82ac89272058f50(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e82ac89272058f50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e82ac89272058f50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E82AC89272058F50,
        GROUP_NAME,
        "count_rust_surveyon_d_d_d_e82ac89272058f50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e82ac89272058f50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e82ac89272058f50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e82ac89272058f50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e82ac89272058f50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e82ac89272058f50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e82ac89272058f50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e82ac89272058f50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e82ac89272058f50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e82ac89272058f50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e82ac89272058f50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e82ac89272058f50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e82ac89272058f50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e82ac89272058f50)]
    fn rust_e82ac89272058f50(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e82ac89272058f50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e82ac89272058f50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E82AC89272058F50,
        GROUP_NAME,
        "count_rust_surveyon_d_d_d_e82ac89272058f50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e82ac89272058f50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e82ac89272058f50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e82ac89272058f50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e82ac89272058f50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e82ac89272058f50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e82ac89272058f50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e82ac89272058f50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e82ac89272058f50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e82ac89272058f50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e82ac89272058f50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e82ac89272058f50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e82ac89272058f50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e82ac89272058f50)]
    fn reference_e82ac89272058f50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e82ac89272058f50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed24f9ad8ebe84b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ED24F9AD8EBE84B9,
        GROUP_NAME,
        "count_pcre_cf_d_d_s_ed24f9ad8ebe84b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ed24f9ad8ebe84b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed24f9ad8ebe84b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed24f9ad8ebe84b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed24f9ad8ebe84b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed24f9ad8ebe84b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed24f9ad8ebe84b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed24f9ad8ebe84b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed24f9ad8ebe84b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed24f9ad8ebe84b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed24f9ad8ebe84b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed24f9ad8ebe84b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed24f9ad8ebe84b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed24f9ad8ebe84b9)]
    fn native_ed24f9ad8ebe84b9(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed24f9ad8ebe84b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed24f9ad8ebe84b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED24F9AD8EBE84B9,
        GROUP_NAME,
        "count_rust_cf_d_d_s_ed24f9ad8ebe84b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed24f9ad8ebe84b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed24f9ad8ebe84b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed24f9ad8ebe84b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed24f9ad8ebe84b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed24f9ad8ebe84b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed24f9ad8ebe84b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed24f9ad8ebe84b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed24f9ad8ebe84b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed24f9ad8ebe84b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed24f9ad8ebe84b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed24f9ad8ebe84b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed24f9ad8ebe84b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed24f9ad8ebe84b9)]
    fn rust_ed24f9ad8ebe84b9(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed24f9ad8ebe84b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed24f9ad8ebe84b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED24F9AD8EBE84B9,
        GROUP_NAME,
        "count_rust_cf_d_d_s_ed24f9ad8ebe84b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed24f9ad8ebe84b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed24f9ad8ebe84b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed24f9ad8ebe84b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed24f9ad8ebe84b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed24f9ad8ebe84b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed24f9ad8ebe84b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed24f9ad8ebe84b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed24f9ad8ebe84b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed24f9ad8ebe84b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed24f9ad8ebe84b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed24f9ad8ebe84b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed24f9ad8ebe84b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed24f9ad8ebe84b9)]
    fn reference_ed24f9ad8ebe84b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed24f9ad8ebe84b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53c651f0b082c40e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53C651F0B082C40E,
        GROUP_NAME,
        "count_pcre_date_53c651f0b082c40e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53c651f0b082c40e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53c651f0b082c40e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53c651f0b082c40e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53c651f0b082c40e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53c651f0b082c40e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53c651f0b082c40e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53c651f0b082c40e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53c651f0b082c40e)]
    #[bench::space_run(args = (8usize), setup = setup_native_53c651f0b082c40e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53c651f0b082c40e)]
    #[bench::alternating(args = (10usize), setup = setup_native_53c651f0b082c40e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53c651f0b082c40e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53c651f0b082c40e)]
    fn native_53c651f0b082c40e(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53c651f0b082c40e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53c651f0b082c40e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_53C651F0B082C40E, GROUP_NAME, "count_rust_date_53c651f0b082c40e")]
    #[bench::empty(args = (0usize), setup = setup_rust_53c651f0b082c40e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53c651f0b082c40e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53c651f0b082c40e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53c651f0b082c40e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53c651f0b082c40e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53c651f0b082c40e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53c651f0b082c40e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53c651f0b082c40e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53c651f0b082c40e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53c651f0b082c40e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53c651f0b082c40e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53c651f0b082c40e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53c651f0b082c40e)]
    fn rust_53c651f0b082c40e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53c651f0b082c40e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53c651f0b082c40e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53C651F0B082C40E,
        GROUP_NAME,
        "count_rust_date_53c651f0b082c40e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53c651f0b082c40e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53c651f0b082c40e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53c651f0b082c40e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53c651f0b082c40e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53c651f0b082c40e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53c651f0b082c40e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53c651f0b082c40e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53c651f0b082c40e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53c651f0b082c40e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53c651f0b082c40e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53c651f0b082c40e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53c651f0b082c40e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53c651f0b082c40e)]
    fn reference_53c651f0b082c40e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53c651f0b082c40e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a67542a65a90f407(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A67542A65A90F407,
        GROUP_NAME,
        "count_pcre_lg_1_100_mozilla_a67542a65a90f407"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a67542a65a90f407)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a67542a65a90f407)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a67542a65a90f407)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a67542a65a90f407)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a67542a65a90f407)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a67542a65a90f407)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a67542a65a90f407)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a67542a65a90f407)]
    #[bench::space_run(args = (8usize), setup = setup_native_a67542a65a90f407)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a67542a65a90f407)]
    #[bench::alternating(args = (10usize), setup = setup_native_a67542a65a90f407)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a67542a65a90f407)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a67542a65a90f407)]
    fn native_a67542a65a90f407(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a67542a65a90f407"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a67542a65a90f407(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A67542A65A90F407,
        GROUP_NAME,
        "count_rust_lg_1_100_mozilla_a67542a65a90f407"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a67542a65a90f407)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a67542a65a90f407)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a67542a65a90f407)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a67542a65a90f407)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a67542a65a90f407)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a67542a65a90f407)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a67542a65a90f407)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a67542a65a90f407)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a67542a65a90f407)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a67542a65a90f407)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a67542a65a90f407)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a67542a65a90f407)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a67542a65a90f407)]
    fn rust_a67542a65a90f407(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a67542a65a90f407"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a67542a65a90f407(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A67542A65A90F407,
        GROUP_NAME,
        "count_rust_lg_1_100_mozilla_a67542a65a90f407"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a67542a65a90f407)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a67542a65a90f407)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a67542a65a90f407)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a67542a65a90f407)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a67542a65a90f407)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a67542a65a90f407)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a67542a65a90f407)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a67542a65a90f407)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a67542a65a90f407)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a67542a65a90f407)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a67542a65a90f407)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a67542a65a90f407)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a67542a65a90f407)]
    fn reference_a67542a65a90f407(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a67542a65a90f407"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd1c842387039a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD1C842387039A29,
        GROUP_NAME,
        "count_rust_roku_dvp_d_d_bd1c842387039a29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd1c842387039a29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd1c842387039a29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd1c842387039a29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd1c842387039a29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd1c842387039a29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd1c842387039a29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd1c842387039a29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd1c842387039a29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd1c842387039a29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd1c842387039a29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd1c842387039a29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd1c842387039a29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd1c842387039a29)]
    fn rust_bd1c842387039a29(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd1c842387039a29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd1c842387039a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD1C842387039A29,
        GROUP_NAME,
        "count_rust_roku_dvp_d_d_bd1c842387039a29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd1c842387039a29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd1c842387039a29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd1c842387039a29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd1c842387039a29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd1c842387039a29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd1c842387039a29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd1c842387039a29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd1c842387039a29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd1c842387039a29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd1c842387039a29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd1c842387039a29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd1c842387039a29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd1c842387039a29)]
    fn reference_bd1c842387039a29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd1c842387039a29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db4c3c14b5e40b0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB4C3C14B5E40B0F,
        GROUP_NAME,
        "count_rust_env_node_version_db4c3c14b5e40b0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db4c3c14b5e40b0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db4c3c14b5e40b0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db4c3c14b5e40b0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db4c3c14b5e40b0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db4c3c14b5e40b0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db4c3c14b5e40b0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db4c3c14b5e40b0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db4c3c14b5e40b0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db4c3c14b5e40b0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db4c3c14b5e40b0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db4c3c14b5e40b0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db4c3c14b5e40b0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db4c3c14b5e40b0f)]
    fn rust_db4c3c14b5e40b0f(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db4c3c14b5e40b0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db4c3c14b5e40b0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB4C3C14B5E40B0F,
        GROUP_NAME,
        "count_rust_env_node_version_db4c3c14b5e40b0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db4c3c14b5e40b0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db4c3c14b5e40b0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db4c3c14b5e40b0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db4c3c14b5e40b0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db4c3c14b5e40b0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db4c3c14b5e40b0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db4c3c14b5e40b0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db4c3c14b5e40b0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db4c3c14b5e40b0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db4c3c14b5e40b0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db4c3c14b5e40b0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db4c3c14b5e40b0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db4c3c14b5e40b0f)]
    fn reference_db4c3c14b5e40b0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db4c3c14b5e40b0f"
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
                criterion::BenchmarkId::new(NATIVE_BB0BCB842E00C29D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb0bcb842e00c29d(regime);
                    bencher.iter(|| native_bb0bcb842e00c29d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB0BCB842E00C29D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb0bcb842e00c29d(regime);
                    bencher.iter(|| rust_bb0bcb842e00c29d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB0BCB842E00C29D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb0bcb842e00c29d(regime);
                    bencher.iter(|| reference_bb0bcb842e00c29d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BEEBB2B67D0FC751.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_beebb2b67d0fc751(regime);
                    bencher.iter(|| native_beebb2b67d0fc751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEEBB2B67D0FC751.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_beebb2b67d0fc751(regime);
                    bencher.iter(|| rust_beebb2b67d0fc751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEEBB2B67D0FC751.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_beebb2b67d0fc751(regime);
                    bencher.iter(|| reference_beebb2b67d0fc751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D6FF41BE1292EFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d6ff41be1292eff(regime);
                    bencher.iter(|| native_9d6ff41be1292eff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D6FF41BE1292EFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d6ff41be1292eff(regime);
                    bencher.iter(|| rust_9d6ff41be1292eff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D6FF41BE1292EFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d6ff41be1292eff(regime);
                    bencher.iter(|| reference_9d6ff41be1292eff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_777A5DDC4C44CAAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_777a5ddc4c44caac(regime);
                    bencher.iter(|| native_777a5ddc4c44caac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_777A5DDC4C44CAAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_777a5ddc4c44caac(regime);
                    bencher.iter(|| rust_777a5ddc4c44caac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_777A5DDC4C44CAAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_777a5ddc4c44caac(regime);
                    bencher.iter(|| reference_777a5ddc4c44caac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_229CFECD9D212118.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_229cfecd9d212118(regime);
                    bencher.iter(|| rust_229cfecd9d212118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_229CFECD9D212118.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_229cfecd9d212118(regime);
                    bencher.iter(|| reference_229cfecd9d212118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EEDA85822D2E2B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0eeda85822d2e2b6(regime);
                    bencher.iter(|| native_0eeda85822d2e2b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EEDA85822D2E2B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0eeda85822d2e2b6(regime);
                    bencher.iter(|| rust_0eeda85822d2e2b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EEDA85822D2E2B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0eeda85822d2e2b6(regime);
                    bencher.iter(|| reference_0eeda85822d2e2b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5948ED746D6B738A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5948ed746d6b738a(regime);
                    bencher.iter(|| native_5948ed746d6b738a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5948ED746D6B738A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5948ed746d6b738a(regime);
                    bencher.iter(|| rust_5948ed746d6b738a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5948ED746D6B738A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5948ed746d6b738a(regime);
                    bencher.iter(|| reference_5948ed746d6b738a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C69CE092846D9E22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c69ce092846d9e22(regime);
                    bencher.iter(|| native_c69ce092846d9e22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C69CE092846D9E22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c69ce092846d9e22(regime);
                    bencher.iter(|| rust_c69ce092846d9e22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C69CE092846D9E22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c69ce092846d9e22(regime);
                    bencher.iter(|| reference_c69ce092846d9e22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFDBD89DD3683FB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dfdbd89dd3683fb9(regime);
                    bencher.iter(|| native_dfdbd89dd3683fb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFDBD89DD3683FB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfdbd89dd3683fb9(regime);
                    bencher.iter(|| rust_dfdbd89dd3683fb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFDBD89DD3683FB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfdbd89dd3683fb9(regime);
                    bencher.iter(|| reference_dfdbd89dd3683fb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E8D0974011033016.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e8d0974011033016(regime);
                    bencher.iter(|| native_e8d0974011033016(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8D0974011033016.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8d0974011033016(regime);
                    bencher.iter(|| rust_e8d0974011033016(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8D0974011033016.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8d0974011033016(regime);
                    bencher.iter(|| reference_e8d0974011033016(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_26F1F6D2364E5E33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_26f1f6d2364e5e33(regime);
                    bencher.iter(|| native_26f1f6d2364e5e33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26F1F6D2364E5E33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26f1f6d2364e5e33(regime);
                    bencher.iter(|| rust_26f1f6d2364e5e33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26F1F6D2364E5E33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26f1f6d2364e5e33(regime);
                    bencher.iter(|| reference_26f1f6d2364e5e33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CECE37A32F3A6648.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cece37a32f3a6648(regime);
                    bencher.iter(|| native_cece37a32f3a6648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CECE37A32F3A6648.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cece37a32f3a6648(regime);
                    bencher.iter(|| rust_cece37a32f3a6648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CECE37A32F3A6648.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cece37a32f3a6648(regime);
                    bencher.iter(|| reference_cece37a32f3a6648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E57DB03A5836BBC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e57db03a5836bbc6(regime);
                    bencher.iter(|| native_e57db03a5836bbc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E57DB03A5836BBC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e57db03a5836bbc6(regime);
                    bencher.iter(|| rust_e57db03a5836bbc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E57DB03A5836BBC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e57db03a5836bbc6(regime);
                    bencher.iter(|| reference_e57db03a5836bbc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_768BBCE3CAF7D6B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_768bbce3caf7d6b3(regime);
                    bencher.iter(|| native_768bbce3caf7d6b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_768BBCE3CAF7D6B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_768bbce3caf7d6b3(regime);
                    bencher.iter(|| rust_768bbce3caf7d6b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_768BBCE3CAF7D6B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_768bbce3caf7d6b3(regime);
                    bencher.iter(|| reference_768bbce3caf7d6b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8A72BEF63FA2318.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8a72bef63fa2318(regime);
                    bencher.iter(|| native_a8a72bef63fa2318(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8A72BEF63FA2318.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8a72bef63fa2318(regime);
                    bencher.iter(|| rust_a8a72bef63fa2318(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8A72BEF63FA2318.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8a72bef63fa2318(regime);
                    bencher.iter(|| reference_a8a72bef63fa2318(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10CF1900E21D5A46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10cf1900e21d5a46(regime);
                    bencher.iter(|| native_10cf1900e21d5a46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10CF1900E21D5A46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10cf1900e21d5a46(regime);
                    bencher.iter(|| rust_10cf1900e21d5a46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10CF1900E21D5A46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10cf1900e21d5a46(regime);
                    bencher.iter(|| reference_10cf1900e21d5a46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92686175C9C8E583.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92686175c9c8e583(regime);
                    bencher.iter(|| native_92686175c9c8e583(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92686175C9C8E583.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92686175c9c8e583(regime);
                    bencher.iter(|| rust_92686175c9c8e583(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92686175C9C8E583.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92686175c9c8e583(regime);
                    bencher.iter(|| reference_92686175c9c8e583(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_388136DEB3E1F584.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_388136deb3e1f584(regime);
                    bencher.iter(|| native_388136deb3e1f584(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_388136DEB3E1F584.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_388136deb3e1f584(regime);
                    bencher.iter(|| rust_388136deb3e1f584(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_388136DEB3E1F584.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_388136deb3e1f584(regime);
                    bencher.iter(|| reference_388136deb3e1f584(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E34FDADF6501BAA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e34fdadf6501baa6(regime);
                    bencher.iter(|| native_e34fdadf6501baa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E34FDADF6501BAA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e34fdadf6501baa6(regime);
                    bencher.iter(|| rust_e34fdadf6501baa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E34FDADF6501BAA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e34fdadf6501baa6(regime);
                    bencher.iter(|| reference_e34fdadf6501baa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A09C290EEC96251.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a09c290eec96251(regime);
                    bencher.iter(|| native_1a09c290eec96251(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A09C290EEC96251.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a09c290eec96251(regime);
                    bencher.iter(|| rust_1a09c290eec96251(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A09C290EEC96251.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a09c290eec96251(regime);
                    bencher.iter(|| reference_1a09c290eec96251(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2073593636EFE1E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2073593636efe1e8(regime);
                    bencher.iter(|| native_2073593636efe1e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2073593636EFE1E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2073593636efe1e8(regime);
                    bencher.iter(|| rust_2073593636efe1e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2073593636EFE1E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2073593636efe1e8(regime);
                    bencher.iter(|| reference_2073593636efe1e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65DD7BE6BB041643.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65dd7be6bb041643(regime);
                    bencher.iter(|| native_65dd7be6bb041643(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65DD7BE6BB041643.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65dd7be6bb041643(regime);
                    bencher.iter(|| rust_65dd7be6bb041643(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65DD7BE6BB041643.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65dd7be6bb041643(regime);
                    bencher.iter(|| reference_65dd7be6bb041643(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D09643CD25F905AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d09643cd25f905ad(regime);
                    bencher.iter(|| native_d09643cd25f905ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D09643CD25F905AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d09643cd25f905ad(regime);
                    bencher.iter(|| rust_d09643cd25f905ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D09643CD25F905AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d09643cd25f905ad(regime);
                    bencher.iter(|| reference_d09643cd25f905ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F2EC1D3919C1075C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f2ec1d3919c1075c(regime);
                    bencher.iter(|| native_f2ec1d3919c1075c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2EC1D3919C1075C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2ec1d3919c1075c(regime);
                    bencher.iter(|| rust_f2ec1d3919c1075c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2EC1D3919C1075C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2ec1d3919c1075c(regime);
                    bencher.iter(|| reference_f2ec1d3919c1075c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7749DE41A9C29863.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7749de41a9c29863(regime);
                    bencher.iter(|| native_7749de41a9c29863(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7749DE41A9C29863.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7749de41a9c29863(regime);
                    bencher.iter(|| rust_7749de41a9c29863(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7749DE41A9C29863.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7749de41a9c29863(regime);
                    bencher.iter(|| reference_7749de41a9c29863(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B076018BF873C7D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b076018bf873c7d4(regime);
                    bencher.iter(|| native_b076018bf873c7d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B076018BF873C7D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b076018bf873c7d4(regime);
                    bencher.iter(|| rust_b076018bf873c7d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B076018BF873C7D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b076018bf873c7d4(regime);
                    bencher.iter(|| reference_b076018bf873c7d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E82AC89272058F50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e82ac89272058f50(regime);
                    bencher.iter(|| native_e82ac89272058f50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E82AC89272058F50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e82ac89272058f50(regime);
                    bencher.iter(|| rust_e82ac89272058f50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E82AC89272058F50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e82ac89272058f50(regime);
                    bencher.iter(|| reference_e82ac89272058f50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED24F9AD8EBE84B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed24f9ad8ebe84b9(regime);
                    bencher.iter(|| native_ed24f9ad8ebe84b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED24F9AD8EBE84B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed24f9ad8ebe84b9(regime);
                    bencher.iter(|| rust_ed24f9ad8ebe84b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED24F9AD8EBE84B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed24f9ad8ebe84b9(regime);
                    bencher.iter(|| reference_ed24f9ad8ebe84b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53C651F0B082C40E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53c651f0b082c40e(regime);
                    bencher.iter(|| native_53c651f0b082c40e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53C651F0B082C40E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53c651f0b082c40e(regime);
                    bencher.iter(|| rust_53c651f0b082c40e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53C651F0B082C40E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53c651f0b082c40e(regime);
                    bencher.iter(|| reference_53c651f0b082c40e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A67542A65A90F407.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a67542a65a90f407(regime);
                    bencher.iter(|| native_a67542a65a90f407(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A67542A65A90F407.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a67542a65a90f407(regime);
                    bencher.iter(|| rust_a67542a65a90f407(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A67542A65A90F407.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a67542a65a90f407(regime);
                    bencher.iter(|| reference_a67542a65a90f407(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD1C842387039A29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd1c842387039a29(regime);
                    bencher.iter(|| rust_bd1c842387039a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD1C842387039A29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd1c842387039a29(regime);
                    bencher.iter(|| reference_bd1c842387039a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB4C3C14B5E40B0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db4c3c14b5e40b0f(regime);
                    bencher.iter(|| rust_db4c3c14b5e40b0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB4C3C14B5E40B0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db4c3c14b5e40b0f(regime);
                    bencher.iter(|| reference_db4c3c14b5e40b0f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_BB0BCB842E00C29D , RUST_BB0BCB842E00C29D , REFERENCE_BB0BCB842E00C29D , NATIVE_BEEBB2B67D0FC751 , RUST_BEEBB2B67D0FC751 , REFERENCE_BEEBB2B67D0FC751 , NATIVE_9D6FF41BE1292EFF , RUST_9D6FF41BE1292EFF , REFERENCE_9D6FF41BE1292EFF , NATIVE_777A5DDC4C44CAAC , RUST_777A5DDC4C44CAAC , REFERENCE_777A5DDC4C44CAAC , RUST_229CFECD9D212118 , REFERENCE_229CFECD9D212118 , NATIVE_0EEDA85822D2E2B6 , RUST_0EEDA85822D2E2B6 , REFERENCE_0EEDA85822D2E2B6 , NATIVE_5948ED746D6B738A , RUST_5948ED746D6B738A , REFERENCE_5948ED746D6B738A , NATIVE_C69CE092846D9E22 , RUST_C69CE092846D9E22 , REFERENCE_C69CE092846D9E22 , NATIVE_DFDBD89DD3683FB9 , RUST_DFDBD89DD3683FB9 , REFERENCE_DFDBD89DD3683FB9 , NATIVE_E8D0974011033016 , RUST_E8D0974011033016 , REFERENCE_E8D0974011033016 , NATIVE_26F1F6D2364E5E33 , RUST_26F1F6D2364E5E33 , REFERENCE_26F1F6D2364E5E33 , NATIVE_CECE37A32F3A6648 , RUST_CECE37A32F3A6648 , REFERENCE_CECE37A32F3A6648 , NATIVE_E57DB03A5836BBC6 , RUST_E57DB03A5836BBC6 , REFERENCE_E57DB03A5836BBC6 , NATIVE_768BBCE3CAF7D6B3 , RUST_768BBCE3CAF7D6B3 , REFERENCE_768BBCE3CAF7D6B3 , NATIVE_A8A72BEF63FA2318 , RUST_A8A72BEF63FA2318 , REFERENCE_A8A72BEF63FA2318 , NATIVE_10CF1900E21D5A46 , RUST_10CF1900E21D5A46 , REFERENCE_10CF1900E21D5A46 , NATIVE_92686175C9C8E583 , RUST_92686175C9C8E583 , REFERENCE_92686175C9C8E583 , NATIVE_388136DEB3E1F584 , RUST_388136DEB3E1F584 , REFERENCE_388136DEB3E1F584 , NATIVE_E34FDADF6501BAA6 , RUST_E34FDADF6501BAA6 , REFERENCE_E34FDADF6501BAA6 , NATIVE_1A09C290EEC96251 , RUST_1A09C290EEC96251 , REFERENCE_1A09C290EEC96251 , NATIVE_2073593636EFE1E8 , RUST_2073593636EFE1E8 , REFERENCE_2073593636EFE1E8 , NATIVE_65DD7BE6BB041643 , RUST_65DD7BE6BB041643 , REFERENCE_65DD7BE6BB041643 , NATIVE_D09643CD25F905AD , RUST_D09643CD25F905AD , REFERENCE_D09643CD25F905AD , NATIVE_F2EC1D3919C1075C , RUST_F2EC1D3919C1075C , REFERENCE_F2EC1D3919C1075C , NATIVE_7749DE41A9C29863 , RUST_7749DE41A9C29863 , REFERENCE_7749DE41A9C29863 , NATIVE_B076018BF873C7D4 , RUST_B076018BF873C7D4 , REFERENCE_B076018BF873C7D4 , NATIVE_E82AC89272058F50 , RUST_E82AC89272058F50 , REFERENCE_E82AC89272058F50 , NATIVE_ED24F9AD8EBE84B9 , RUST_ED24F9AD8EBE84B9 , REFERENCE_ED24F9AD8EBE84B9 , NATIVE_53C651F0B082C40E , RUST_53C651F0B082C40E , REFERENCE_53C651F0B082C40E , NATIVE_A67542A65A90F407 , RUST_A67542A65A90F407 , REFERENCE_A67542A65A90F407 , RUST_BD1C842387039A29 , REFERENCE_BD1C842387039A29 , RUST_DB4C3C14B5E40B0F , REFERENCE_DB4C3C14B5E40B0F] , } , } ,);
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
