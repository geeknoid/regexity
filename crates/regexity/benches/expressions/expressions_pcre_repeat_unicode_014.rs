//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_014";
regexity::regex!(Native0, "error status: (\\S+)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "error status: (\\S+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "/place/([^/\\?]+)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "/place/([^/\\?]+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "Firefox/([\\w.]+)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "Firefox/([\\w.]+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "%h:([\\w_-]+)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "%h:([\\w_-]+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "symbol=([^;]+)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "symbol=([^;]+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "proxyport=([^;]+)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "proxyport=([^;]+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "prefix=([^\\s&]+)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "prefix=([^\\s&]+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "# Template Dependency: (\\S+)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "# Template Dependency: (\\S+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\$options\\['([^']+)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\$options\\['([^']+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "boundary=\"([^\"]+)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "boundary=\"([^\"]+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "Short/ no insert: (\\S+)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "Short/ no insert: (\\S+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "genegrp=([^; ]+)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "genegrp=([^; ]+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "transgrp=([^; ]+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "transgrp=([^; ]+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "auth=([^\\s&]+)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "auth=([^\\s&]+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "redirecting to (?<remote>\\S+)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "redirecting to (?<remote>\\S+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\* CAPABILITY (.+)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\* CAPABILITY (.+)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "Chrome/(\\d+)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "Chrome/(\\d+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "UNIQUE constraint failed: (.+)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "UNIQUE constraint failed: (.+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "INSTALL_BASE=(\\S+)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "INSTALL_BASE=(\\S+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "genegrp=([^;]+)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "genegrp=([^;]+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "dbxref=FlyBase:(\\w+)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "dbxref=FlyBase:(\\w+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "Bio::OntologyIO::(\\S+)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "Bio::OntologyIO::(\\S+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "proxy=([^;]+)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "proxy=([^;]+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "<errortext>([^<]+)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "<errortext>([^<]+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "/plugins/([^/]+)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "/plugins/([^/]+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "Module::Build version ([\\d\\.]+)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "Module::Build version ([\\d\\.]+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, ":\\/\\/([^\\/]+)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, ":\\/\\/([^\\/]+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "ICU version ([\\d\\.]+)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "ICU version ([\\d\\.]+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, " at line (\\d+)[ .]", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, " at line (\\d+)[ .]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "Fedora Linux (\\d+)[.\\d]*", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "Fedora Linux (\\d+)[.\\d]*", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "<\\/([\\w]+)[^>]*>", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "<\\/([\\w]+)[^>]*>", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "data\\-property-(?<property>[^=]+)\\s*=\\s*\\\"(?<value>[^\\\"]+)\\\"",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "data\\-property-(?<property>[^=]+)\\s*=\\s*\\\"(?<value>[^\\\"]+)\\\"",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13238usize,
        id: "3d0cba051bad8308",
        pattern: "error status: (\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/DismanPing.pm",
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
        index: 3643usize,
        id: "3f24c5e68167d878",
        pattern: "/place/([^/\\?]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/google_maps_onebox.rb",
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
        index: 4843usize,
        id: "4095886bf4f6babe",
        pattern: "Firefox/([\\w.]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Utils/UserAgentParser.php",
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
        index: 413usize,
        id: "432deed55c2989e9",
        pattern: "%h:([\\w_-]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/markasjunk/drivers/cmd_learn.php",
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
        index: 13788usize,
        id: "4c5a15a1aae2be25",
        pattern: "symbol=([^;]+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/bin/bp_process_gadfly",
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
        index: 13669usize,
        id: "503a01a516a9dae4",
        pattern: "proxyport=([^;]+)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsimport.perl",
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
        index: 13657usize,
        id: "57ef074dae2e513d",
        pattern: "prefix=([^\\s&]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Session/drivers/Session_redis_driver.php",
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
        index: 295usize,
        id: "5a1902e0fd691dbc",
        pattern: "# Template Dependency: (\\S+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionview/lib/action_view/dependency_tracker/erb_tracker.rb",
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
        index: 6342usize,
        id: "6191d118520199de",
        pattern: "\\$options\\['([^']+)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Console/Command/DevShell.php",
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
        index: 13115usize,
        id: "6f4751390fcb153c",
        pattern: "boundary=\"([^\"]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/enigma/lib/enigma_mime_message.php",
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
        index: 5160usize,
        id: "7133a99093d1b1b1",
        pattern: "Short/ no insert: (\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Lucy.pm",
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
        index: 13308usize,
        id: "71d093e44ee736e3",
        pattern: "genegrp=([^; ]+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/bin/bp_process_gadfly",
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
        index: 13824usize,
        id: "7851ea20c8cbbf52",
        pattern: "transgrp=([^; ]+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/bin/bp_process_gadfly",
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
        index: 13090usize,
        id: "7c44015b5ff6fab7",
        pattern: "auth=([^\\s&]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Session/drivers/Session_redis_driver.php",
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
        index: 13689usize,
        id: "7dccdedd8c3d83a4",
        pattern: "redirecting to (?<remote>\\S+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/tap.rb",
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
        index: 6555usize,
        id: "7ffb4891d16acfdf",
        pattern: "\\* CAPABILITY (.+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 4770usize,
        id: "84ec8004a26763ec",
        pattern: "Chrome/(\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/media.php",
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
        index: 5202usize,
        id: "8d5a14a826eef442",
        pattern: "UNIQUE constraint failed: (.+)",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/SQLiteConnection.php",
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
        index: 4903usize,
        id: "90ebc81f7b6768e8",
        pattern: "INSTALL_BASE=(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/Menlo-Legacy/lib/Menlo/CLI/Compat.pm",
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
        index: 13309usize,
        id: "9fea8375f761aebb",
        pattern: "genegrp=([^;]+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/bin/bp_process_gadfly",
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
        index: 13192usize,
        id: "a2c4283c5a33b7d8",
        pattern: "dbxref=FlyBase:(\\w+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/bin/bp_process_gadfly",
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
        index: 4662usize,
        id: "cc50df50f904a7f1",
        pattern: "Bio::OntologyIO::(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/OntologyIO.pm",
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
        index: 13668usize,
        id: "ce0cdc4911a4e7ff",
        pattern: "proxy=([^;]+)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsimport.perl",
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
        index: 4387usize,
        id: "d6baf48516ba05f4",
        pattern: "<errortext>([^<]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/spellchecker/googie.php",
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
        index: 3644usize,
        id: "de5755a3cf797fb8",
        pattern: "/plugins/([^/]+)",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Pod/HTMLBatch.pm",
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
        index: 4984usize,
        id: "e26dab35e63c988d",
        pattern: "Module::Build version ([\\d\\.]+)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Parse/PMFile.pm",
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
        index: 3727usize,
        id: "e4b265b00afbda36",
        pattern: ":\\/\\/([^\\/]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/validators/UrlValidator.php",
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
        index: 4897usize,
        id: "e97fba3a901f661a",
        pattern: "ICU version ([\\d\\.]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Intl/Resources/bin/common.php",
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
        index: 224usize,
        id: "4c0e3a803883c8f2",
        pattern: " at line (\\d+)[ .]",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Command/TwigLintCommand.php",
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
        index: 4839usize,
        id: "57815a355d00eab0",
        pattern: "Fedora Linux (\\d+)[.\\d]*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/formula-analytics.rb",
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
        index: 4317usize,
        id: "08e0025441d5adad",
        pattern: "<\\/([\\w]+)[^>]*>",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Utility/Text.php",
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
        index: 13189usize,
        id: "3e8edf6b6162008a",
        pattern: "data\\-property-(?<property>[^=]+)\\s*=\\s*\\\"(?<value>[^\\\"]+)\\\"",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/classes/PageManager.php",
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
    fn setup_rust_3d0cba051bad8308(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D0CBA051BAD8308,
        GROUP_NAME,
        "count_rust_error_status_s_3d0cba051bad8308"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d0cba051bad8308)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d0cba051bad8308)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d0cba051bad8308)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d0cba051bad8308)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d0cba051bad8308)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d0cba051bad8308)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d0cba051bad8308)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d0cba051bad8308)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d0cba051bad8308)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d0cba051bad8308)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d0cba051bad8308)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d0cba051bad8308)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d0cba051bad8308)]
    fn rust_3d0cba051bad8308(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d0cba051bad8308"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d0cba051bad8308(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D0CBA051BAD8308,
        GROUP_NAME,
        "count_rust_error_status_s_3d0cba051bad8308"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d0cba051bad8308)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d0cba051bad8308)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d0cba051bad8308)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d0cba051bad8308)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d0cba051bad8308)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d0cba051bad8308)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d0cba051bad8308)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d0cba051bad8308)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d0cba051bad8308)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d0cba051bad8308)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d0cba051bad8308)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d0cba051bad8308)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d0cba051bad8308)]
    fn reference_3d0cba051bad8308(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d0cba051bad8308"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f24c5e68167d878(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3F24C5E68167D878, GROUP_NAME, "count_rust_place_3f24c5e68167d878")]
    #[bench::empty(args = (0usize), setup = setup_rust_3f24c5e68167d878)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f24c5e68167d878)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f24c5e68167d878)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f24c5e68167d878)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f24c5e68167d878)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f24c5e68167d878)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f24c5e68167d878)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f24c5e68167d878)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f24c5e68167d878)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f24c5e68167d878)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f24c5e68167d878)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f24c5e68167d878)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f24c5e68167d878)]
    fn rust_3f24c5e68167d878(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f24c5e68167d878"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f24c5e68167d878(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F24C5E68167D878,
        GROUP_NAME,
        "count_rust_place_3f24c5e68167d878"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f24c5e68167d878)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f24c5e68167d878)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f24c5e68167d878)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f24c5e68167d878)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f24c5e68167d878)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f24c5e68167d878)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f24c5e68167d878)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f24c5e68167d878)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f24c5e68167d878)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f24c5e68167d878)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f24c5e68167d878)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f24c5e68167d878)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f24c5e68167d878)]
    fn reference_3f24c5e68167d878(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f24c5e68167d878"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4095886bf4f6babe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4095886BF4F6BABE,
        GROUP_NAME,
        "count_pcre_firefox_w_4095886bf4f6babe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4095886bf4f6babe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4095886bf4f6babe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4095886bf4f6babe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4095886bf4f6babe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4095886bf4f6babe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4095886bf4f6babe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4095886bf4f6babe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4095886bf4f6babe)]
    #[bench::space_run(args = (8usize), setup = setup_native_4095886bf4f6babe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4095886bf4f6babe)]
    #[bench::alternating(args = (10usize), setup = setup_native_4095886bf4f6babe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4095886bf4f6babe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4095886bf4f6babe)]
    fn native_4095886bf4f6babe(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4095886bf4f6babe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4095886bf4f6babe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4095886BF4F6BABE,
        GROUP_NAME,
        "count_rust_firefox_w_4095886bf4f6babe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4095886bf4f6babe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4095886bf4f6babe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4095886bf4f6babe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4095886bf4f6babe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4095886bf4f6babe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4095886bf4f6babe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4095886bf4f6babe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4095886bf4f6babe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4095886bf4f6babe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4095886bf4f6babe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4095886bf4f6babe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4095886bf4f6babe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4095886bf4f6babe)]
    fn rust_4095886bf4f6babe(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4095886bf4f6babe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4095886bf4f6babe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4095886BF4F6BABE,
        GROUP_NAME,
        "count_rust_firefox_w_4095886bf4f6babe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4095886bf4f6babe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4095886bf4f6babe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4095886bf4f6babe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4095886bf4f6babe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4095886bf4f6babe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4095886bf4f6babe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4095886bf4f6babe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4095886bf4f6babe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4095886bf4f6babe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4095886bf4f6babe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4095886bf4f6babe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4095886bf4f6babe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4095886bf4f6babe)]
    fn reference_4095886bf4f6babe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4095886bf4f6babe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_432deed55c2989e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_432DEED55C2989E9, GROUP_NAME, "count_pcre_h_w_432deed55c2989e9")]
    #[bench::empty(args = (0usize), setup = setup_native_432deed55c2989e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_432deed55c2989e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_432deed55c2989e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_432deed55c2989e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_432deed55c2989e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_432deed55c2989e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_432deed55c2989e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_432deed55c2989e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_432deed55c2989e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_432deed55c2989e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_432deed55c2989e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_432deed55c2989e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_432deed55c2989e9)]
    fn native_432deed55c2989e9(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_432deed55c2989e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_432deed55c2989e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_432DEED55C2989E9, GROUP_NAME, "count_rust_h_w_432deed55c2989e9")]
    #[bench::empty(args = (0usize), setup = setup_rust_432deed55c2989e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_432deed55c2989e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_432deed55c2989e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_432deed55c2989e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_432deed55c2989e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_432deed55c2989e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_432deed55c2989e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_432deed55c2989e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_432deed55c2989e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_432deed55c2989e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_432deed55c2989e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_432deed55c2989e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_432deed55c2989e9)]
    fn rust_432deed55c2989e9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_432deed55c2989e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_432deed55c2989e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_432DEED55C2989E9,
        GROUP_NAME,
        "count_rust_h_w_432deed55c2989e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_432deed55c2989e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_432deed55c2989e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_432deed55c2989e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_432deed55c2989e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_432deed55c2989e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_432deed55c2989e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_432deed55c2989e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_432deed55c2989e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_432deed55c2989e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_432deed55c2989e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_432deed55c2989e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_432deed55c2989e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_432deed55c2989e9)]
    fn reference_432deed55c2989e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_432deed55c2989e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c5a15a1aae2be25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C5A15A1AAE2BE25,
        GROUP_NAME,
        "count_rust_symbol_4c5a15a1aae2be25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c5a15a1aae2be25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c5a15a1aae2be25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c5a15a1aae2be25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c5a15a1aae2be25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c5a15a1aae2be25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c5a15a1aae2be25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c5a15a1aae2be25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c5a15a1aae2be25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c5a15a1aae2be25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c5a15a1aae2be25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c5a15a1aae2be25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c5a15a1aae2be25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c5a15a1aae2be25)]
    fn rust_4c5a15a1aae2be25(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c5a15a1aae2be25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c5a15a1aae2be25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C5A15A1AAE2BE25,
        GROUP_NAME,
        "count_rust_symbol_4c5a15a1aae2be25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c5a15a1aae2be25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c5a15a1aae2be25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c5a15a1aae2be25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c5a15a1aae2be25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c5a15a1aae2be25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c5a15a1aae2be25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c5a15a1aae2be25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c5a15a1aae2be25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c5a15a1aae2be25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c5a15a1aae2be25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c5a15a1aae2be25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c5a15a1aae2be25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c5a15a1aae2be25)]
    fn reference_4c5a15a1aae2be25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c5a15a1aae2be25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_503a01a516a9dae4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_503A01A516A9DAE4,
        GROUP_NAME,
        "count_rust_proxyport_503a01a516a9dae4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_503a01a516a9dae4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_503a01a516a9dae4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_503a01a516a9dae4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_503a01a516a9dae4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_503a01a516a9dae4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_503a01a516a9dae4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_503a01a516a9dae4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_503a01a516a9dae4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_503a01a516a9dae4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_503a01a516a9dae4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_503a01a516a9dae4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_503a01a516a9dae4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_503a01a516a9dae4)]
    fn rust_503a01a516a9dae4(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_503a01a516a9dae4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_503a01a516a9dae4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_503A01A516A9DAE4,
        GROUP_NAME,
        "count_rust_proxyport_503a01a516a9dae4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_503a01a516a9dae4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_503a01a516a9dae4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_503a01a516a9dae4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_503a01a516a9dae4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_503a01a516a9dae4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_503a01a516a9dae4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_503a01a516a9dae4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_503a01a516a9dae4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_503a01a516a9dae4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_503a01a516a9dae4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_503a01a516a9dae4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_503a01a516a9dae4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_503a01a516a9dae4)]
    fn reference_503a01a516a9dae4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_503a01a516a9dae4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57ef074dae2e513d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57EF074DAE2E513D,
        GROUP_NAME,
        "count_rust_prefix_s_57ef074dae2e513d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57ef074dae2e513d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57ef074dae2e513d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57ef074dae2e513d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57ef074dae2e513d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57ef074dae2e513d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57ef074dae2e513d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57ef074dae2e513d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57ef074dae2e513d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57ef074dae2e513d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57ef074dae2e513d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57ef074dae2e513d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57ef074dae2e513d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57ef074dae2e513d)]
    fn rust_57ef074dae2e513d(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57ef074dae2e513d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57ef074dae2e513d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57EF074DAE2E513D,
        GROUP_NAME,
        "count_rust_prefix_s_57ef074dae2e513d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57ef074dae2e513d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57ef074dae2e513d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57ef074dae2e513d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57ef074dae2e513d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57ef074dae2e513d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57ef074dae2e513d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57ef074dae2e513d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57ef074dae2e513d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57ef074dae2e513d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57ef074dae2e513d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57ef074dae2e513d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57ef074dae2e513d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57ef074dae2e513d)]
    fn reference_57ef074dae2e513d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57ef074dae2e513d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a1902e0fd691dbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A1902E0FD691DBC,
        GROUP_NAME,
        "count_rust_template_dependency_s_5a1902e0fd691dbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a1902e0fd691dbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a1902e0fd691dbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a1902e0fd691dbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a1902e0fd691dbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a1902e0fd691dbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a1902e0fd691dbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a1902e0fd691dbc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a1902e0fd691dbc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a1902e0fd691dbc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a1902e0fd691dbc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a1902e0fd691dbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a1902e0fd691dbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a1902e0fd691dbc)]
    fn rust_5a1902e0fd691dbc(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a1902e0fd691dbc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a1902e0fd691dbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A1902E0FD691DBC,
        GROUP_NAME,
        "count_rust_template_dependency_s_5a1902e0fd691dbc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a1902e0fd691dbc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a1902e0fd691dbc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a1902e0fd691dbc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a1902e0fd691dbc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a1902e0fd691dbc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a1902e0fd691dbc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a1902e0fd691dbc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a1902e0fd691dbc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a1902e0fd691dbc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a1902e0fd691dbc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a1902e0fd691dbc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a1902e0fd691dbc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a1902e0fd691dbc)]
    fn reference_5a1902e0fd691dbc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a1902e0fd691dbc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6191d118520199de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6191D118520199DE,
        GROUP_NAME,
        "count_rust_options_6191d118520199de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6191d118520199de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6191d118520199de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6191d118520199de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6191d118520199de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6191d118520199de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6191d118520199de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6191d118520199de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6191d118520199de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6191d118520199de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6191d118520199de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6191d118520199de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6191d118520199de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6191d118520199de)]
    fn rust_6191d118520199de(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6191d118520199de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6191d118520199de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6191D118520199DE,
        GROUP_NAME,
        "count_rust_options_6191d118520199de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6191d118520199de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6191d118520199de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6191d118520199de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6191d118520199de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6191d118520199de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6191d118520199de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6191d118520199de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6191d118520199de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6191d118520199de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6191d118520199de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6191d118520199de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6191d118520199de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6191d118520199de)]
    fn reference_6191d118520199de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6191d118520199de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f4751390fcb153c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F4751390FCB153C,
        GROUP_NAME,
        "count_rust_boundary_6f4751390fcb153c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f4751390fcb153c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f4751390fcb153c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f4751390fcb153c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f4751390fcb153c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f4751390fcb153c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f4751390fcb153c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f4751390fcb153c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f4751390fcb153c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f4751390fcb153c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f4751390fcb153c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f4751390fcb153c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f4751390fcb153c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f4751390fcb153c)]
    fn rust_6f4751390fcb153c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f4751390fcb153c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f4751390fcb153c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F4751390FCB153C,
        GROUP_NAME,
        "count_rust_boundary_6f4751390fcb153c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f4751390fcb153c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f4751390fcb153c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f4751390fcb153c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f4751390fcb153c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f4751390fcb153c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f4751390fcb153c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f4751390fcb153c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f4751390fcb153c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f4751390fcb153c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f4751390fcb153c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f4751390fcb153c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f4751390fcb153c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f4751390fcb153c)]
    fn reference_6f4751390fcb153c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f4751390fcb153c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7133a99093d1b1b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7133A99093D1B1B1,
        GROUP_NAME,
        "count_rust_short_no_insert_s_7133a99093d1b1b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7133a99093d1b1b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7133a99093d1b1b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7133a99093d1b1b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7133a99093d1b1b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7133a99093d1b1b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7133a99093d1b1b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7133a99093d1b1b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7133a99093d1b1b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7133a99093d1b1b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7133a99093d1b1b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7133a99093d1b1b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7133a99093d1b1b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7133a99093d1b1b1)]
    fn rust_7133a99093d1b1b1(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7133a99093d1b1b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7133a99093d1b1b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7133A99093D1B1B1,
        GROUP_NAME,
        "count_rust_short_no_insert_s_7133a99093d1b1b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7133a99093d1b1b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7133a99093d1b1b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7133a99093d1b1b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7133a99093d1b1b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7133a99093d1b1b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7133a99093d1b1b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7133a99093d1b1b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7133a99093d1b1b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7133a99093d1b1b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7133a99093d1b1b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7133a99093d1b1b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7133a99093d1b1b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7133a99093d1b1b1)]
    fn reference_7133a99093d1b1b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7133a99093d1b1b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71d093e44ee736e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71D093E44EE736E3,
        GROUP_NAME,
        "count_rust_genegrp_71d093e44ee736e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71d093e44ee736e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71d093e44ee736e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71d093e44ee736e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71d093e44ee736e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71d093e44ee736e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71d093e44ee736e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71d093e44ee736e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71d093e44ee736e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71d093e44ee736e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71d093e44ee736e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71d093e44ee736e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71d093e44ee736e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71d093e44ee736e3)]
    fn rust_71d093e44ee736e3(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71d093e44ee736e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71d093e44ee736e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71D093E44EE736E3,
        GROUP_NAME,
        "count_rust_genegrp_71d093e44ee736e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71d093e44ee736e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71d093e44ee736e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71d093e44ee736e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71d093e44ee736e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71d093e44ee736e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71d093e44ee736e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71d093e44ee736e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71d093e44ee736e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71d093e44ee736e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71d093e44ee736e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71d093e44ee736e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71d093e44ee736e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71d093e44ee736e3)]
    fn reference_71d093e44ee736e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71d093e44ee736e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7851ea20c8cbbf52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7851EA20C8CBBF52,
        GROUP_NAME,
        "count_rust_transgrp_7851ea20c8cbbf52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7851ea20c8cbbf52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7851ea20c8cbbf52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7851ea20c8cbbf52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7851ea20c8cbbf52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7851ea20c8cbbf52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7851ea20c8cbbf52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7851ea20c8cbbf52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7851ea20c8cbbf52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7851ea20c8cbbf52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7851ea20c8cbbf52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7851ea20c8cbbf52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7851ea20c8cbbf52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7851ea20c8cbbf52)]
    fn rust_7851ea20c8cbbf52(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7851ea20c8cbbf52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7851ea20c8cbbf52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7851EA20C8CBBF52,
        GROUP_NAME,
        "count_rust_transgrp_7851ea20c8cbbf52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7851ea20c8cbbf52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7851ea20c8cbbf52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7851ea20c8cbbf52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7851ea20c8cbbf52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7851ea20c8cbbf52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7851ea20c8cbbf52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7851ea20c8cbbf52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7851ea20c8cbbf52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7851ea20c8cbbf52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7851ea20c8cbbf52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7851ea20c8cbbf52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7851ea20c8cbbf52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7851ea20c8cbbf52)]
    fn reference_7851ea20c8cbbf52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7851ea20c8cbbf52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c44015b5ff6fab7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C44015B5FF6FAB7,
        GROUP_NAME,
        "count_rust_auth_s_7c44015b5ff6fab7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c44015b5ff6fab7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c44015b5ff6fab7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c44015b5ff6fab7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c44015b5ff6fab7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c44015b5ff6fab7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c44015b5ff6fab7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c44015b5ff6fab7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c44015b5ff6fab7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c44015b5ff6fab7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c44015b5ff6fab7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c44015b5ff6fab7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c44015b5ff6fab7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c44015b5ff6fab7)]
    fn rust_7c44015b5ff6fab7(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c44015b5ff6fab7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c44015b5ff6fab7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C44015B5FF6FAB7,
        GROUP_NAME,
        "count_rust_auth_s_7c44015b5ff6fab7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c44015b5ff6fab7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c44015b5ff6fab7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c44015b5ff6fab7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c44015b5ff6fab7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c44015b5ff6fab7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c44015b5ff6fab7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c44015b5ff6fab7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c44015b5ff6fab7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c44015b5ff6fab7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c44015b5ff6fab7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c44015b5ff6fab7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c44015b5ff6fab7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c44015b5ff6fab7)]
    fn reference_7c44015b5ff6fab7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c44015b5ff6fab7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7dccdedd8c3d83a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DCCDEDD8C3D83A4,
        GROUP_NAME,
        "count_rust_redirecting_to_remote_s_7dccdedd8c3d83a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7dccdedd8c3d83a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7dccdedd8c3d83a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7dccdedd8c3d83a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7dccdedd8c3d83a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7dccdedd8c3d83a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7dccdedd8c3d83a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7dccdedd8c3d83a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7dccdedd8c3d83a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7dccdedd8c3d83a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7dccdedd8c3d83a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7dccdedd8c3d83a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7dccdedd8c3d83a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7dccdedd8c3d83a4)]
    fn rust_7dccdedd8c3d83a4(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7dccdedd8c3d83a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7dccdedd8c3d83a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DCCDEDD8C3D83A4,
        GROUP_NAME,
        "count_rust_redirecting_to_remote_s_7dccdedd8c3d83a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7dccdedd8c3d83a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7dccdedd8c3d83a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7dccdedd8c3d83a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7dccdedd8c3d83a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7dccdedd8c3d83a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7dccdedd8c3d83a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7dccdedd8c3d83a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7dccdedd8c3d83a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7dccdedd8c3d83a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7dccdedd8c3d83a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7dccdedd8c3d83a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7dccdedd8c3d83a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7dccdedd8c3d83a4)]
    fn reference_7dccdedd8c3d83a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7dccdedd8c3d83a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ffb4891d16acfdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7FFB4891D16ACFDF,
        GROUP_NAME,
        "count_rust_capability_7ffb4891d16acfdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ffb4891d16acfdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ffb4891d16acfdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ffb4891d16acfdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ffb4891d16acfdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ffb4891d16acfdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ffb4891d16acfdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ffb4891d16acfdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ffb4891d16acfdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ffb4891d16acfdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ffb4891d16acfdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ffb4891d16acfdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ffb4891d16acfdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ffb4891d16acfdf)]
    fn rust_7ffb4891d16acfdf(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ffb4891d16acfdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ffb4891d16acfdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FFB4891D16ACFDF,
        GROUP_NAME,
        "count_rust_capability_7ffb4891d16acfdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ffb4891d16acfdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ffb4891d16acfdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ffb4891d16acfdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ffb4891d16acfdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ffb4891d16acfdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ffb4891d16acfdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ffb4891d16acfdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ffb4891d16acfdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ffb4891d16acfdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ffb4891d16acfdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ffb4891d16acfdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ffb4891d16acfdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ffb4891d16acfdf)]
    fn reference_7ffb4891d16acfdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ffb4891d16acfdf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84ec8004a26763ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84EC8004A26763EC,
        GROUP_NAME,
        "count_pcre_chrome_d_84ec8004a26763ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84ec8004a26763ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84ec8004a26763ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84ec8004a26763ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84ec8004a26763ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84ec8004a26763ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84ec8004a26763ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84ec8004a26763ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84ec8004a26763ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_84ec8004a26763ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84ec8004a26763ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_84ec8004a26763ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84ec8004a26763ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84ec8004a26763ec)]
    fn native_84ec8004a26763ec(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84ec8004a26763ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84ec8004a26763ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84EC8004A26763EC,
        GROUP_NAME,
        "count_rust_chrome_d_84ec8004a26763ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84ec8004a26763ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84ec8004a26763ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84ec8004a26763ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84ec8004a26763ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84ec8004a26763ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84ec8004a26763ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84ec8004a26763ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84ec8004a26763ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84ec8004a26763ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84ec8004a26763ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84ec8004a26763ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84ec8004a26763ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84ec8004a26763ec)]
    fn rust_84ec8004a26763ec(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84ec8004a26763ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84ec8004a26763ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84EC8004A26763EC,
        GROUP_NAME,
        "count_rust_chrome_d_84ec8004a26763ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84ec8004a26763ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84ec8004a26763ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84ec8004a26763ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84ec8004a26763ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84ec8004a26763ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84ec8004a26763ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84ec8004a26763ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84ec8004a26763ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84ec8004a26763ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84ec8004a26763ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84ec8004a26763ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84ec8004a26763ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84ec8004a26763ec)]
    fn reference_84ec8004a26763ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84ec8004a26763ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d5a14a826eef442(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D5A14A826EEF442,
        GROUP_NAME,
        "count_rust_unique_constraint_failed_8d5a14a826eef442"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d5a14a826eef442)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d5a14a826eef442)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d5a14a826eef442)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d5a14a826eef442)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d5a14a826eef442)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d5a14a826eef442)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d5a14a826eef442)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d5a14a826eef442)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d5a14a826eef442)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d5a14a826eef442)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d5a14a826eef442)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d5a14a826eef442)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d5a14a826eef442)]
    fn rust_8d5a14a826eef442(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d5a14a826eef442"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d5a14a826eef442(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D5A14A826EEF442,
        GROUP_NAME,
        "count_rust_unique_constraint_failed_8d5a14a826eef442"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d5a14a826eef442)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d5a14a826eef442)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d5a14a826eef442)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d5a14a826eef442)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d5a14a826eef442)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d5a14a826eef442)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d5a14a826eef442)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d5a14a826eef442)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d5a14a826eef442)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d5a14a826eef442)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d5a14a826eef442)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d5a14a826eef442)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d5a14a826eef442)]
    fn reference_8d5a14a826eef442(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d5a14a826eef442"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90ebc81f7b6768e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90EBC81F7B6768E8,
        GROUP_NAME,
        "count_rust_install_base_s_90ebc81f7b6768e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90ebc81f7b6768e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90ebc81f7b6768e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90ebc81f7b6768e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90ebc81f7b6768e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90ebc81f7b6768e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90ebc81f7b6768e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90ebc81f7b6768e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90ebc81f7b6768e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90ebc81f7b6768e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90ebc81f7b6768e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90ebc81f7b6768e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90ebc81f7b6768e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90ebc81f7b6768e8)]
    fn rust_90ebc81f7b6768e8(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90ebc81f7b6768e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90ebc81f7b6768e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90EBC81F7B6768E8,
        GROUP_NAME,
        "count_rust_install_base_s_90ebc81f7b6768e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90ebc81f7b6768e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90ebc81f7b6768e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90ebc81f7b6768e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90ebc81f7b6768e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90ebc81f7b6768e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90ebc81f7b6768e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90ebc81f7b6768e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90ebc81f7b6768e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90ebc81f7b6768e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90ebc81f7b6768e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90ebc81f7b6768e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90ebc81f7b6768e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90ebc81f7b6768e8)]
    fn reference_90ebc81f7b6768e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90ebc81f7b6768e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9fea8375f761aebb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FEA8375F761AEBB,
        GROUP_NAME,
        "count_rust_genegrp_9fea8375f761aebb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9fea8375f761aebb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9fea8375f761aebb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9fea8375f761aebb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9fea8375f761aebb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9fea8375f761aebb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9fea8375f761aebb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9fea8375f761aebb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9fea8375f761aebb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9fea8375f761aebb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9fea8375f761aebb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9fea8375f761aebb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9fea8375f761aebb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9fea8375f761aebb)]
    fn rust_9fea8375f761aebb(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9fea8375f761aebb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fea8375f761aebb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FEA8375F761AEBB,
        GROUP_NAME,
        "count_rust_genegrp_9fea8375f761aebb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fea8375f761aebb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fea8375f761aebb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fea8375f761aebb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fea8375f761aebb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fea8375f761aebb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fea8375f761aebb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fea8375f761aebb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fea8375f761aebb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fea8375f761aebb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fea8375f761aebb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fea8375f761aebb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fea8375f761aebb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fea8375f761aebb)]
    fn reference_9fea8375f761aebb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fea8375f761aebb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2c4283c5a33b7d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2C4283C5A33B7D8,
        GROUP_NAME,
        "count_pcre_dbxref_flybase_w_a2c4283c5a33b7d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2c4283c5a33b7d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2c4283c5a33b7d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2c4283c5a33b7d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2c4283c5a33b7d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2c4283c5a33b7d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2c4283c5a33b7d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2c4283c5a33b7d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2c4283c5a33b7d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2c4283c5a33b7d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2c4283c5a33b7d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2c4283c5a33b7d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2c4283c5a33b7d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2c4283c5a33b7d8)]
    fn native_a2c4283c5a33b7d8(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2c4283c5a33b7d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2c4283c5a33b7d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2C4283C5A33B7D8,
        GROUP_NAME,
        "count_rust_dbxref_flybase_w_a2c4283c5a33b7d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2c4283c5a33b7d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2c4283c5a33b7d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2c4283c5a33b7d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2c4283c5a33b7d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2c4283c5a33b7d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2c4283c5a33b7d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2c4283c5a33b7d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2c4283c5a33b7d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2c4283c5a33b7d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2c4283c5a33b7d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2c4283c5a33b7d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2c4283c5a33b7d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2c4283c5a33b7d8)]
    fn rust_a2c4283c5a33b7d8(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2c4283c5a33b7d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2c4283c5a33b7d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2C4283C5A33B7D8,
        GROUP_NAME,
        "count_rust_dbxref_flybase_w_a2c4283c5a33b7d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2c4283c5a33b7d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2c4283c5a33b7d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2c4283c5a33b7d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2c4283c5a33b7d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2c4283c5a33b7d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2c4283c5a33b7d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2c4283c5a33b7d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2c4283c5a33b7d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2c4283c5a33b7d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2c4283c5a33b7d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2c4283c5a33b7d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2c4283c5a33b7d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2c4283c5a33b7d8)]
    fn reference_a2c4283c5a33b7d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2c4283c5a33b7d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc50df50f904a7f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC50DF50F904A7F1,
        GROUP_NAME,
        "count_rust_bio_ontologyio_s_cc50df50f904a7f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc50df50f904a7f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc50df50f904a7f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc50df50f904a7f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc50df50f904a7f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc50df50f904a7f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc50df50f904a7f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc50df50f904a7f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc50df50f904a7f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc50df50f904a7f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc50df50f904a7f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc50df50f904a7f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc50df50f904a7f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc50df50f904a7f1)]
    fn rust_cc50df50f904a7f1(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc50df50f904a7f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc50df50f904a7f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC50DF50F904A7F1,
        GROUP_NAME,
        "count_rust_bio_ontologyio_s_cc50df50f904a7f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc50df50f904a7f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc50df50f904a7f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc50df50f904a7f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc50df50f904a7f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc50df50f904a7f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc50df50f904a7f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc50df50f904a7f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc50df50f904a7f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc50df50f904a7f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc50df50f904a7f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc50df50f904a7f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc50df50f904a7f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc50df50f904a7f1)]
    fn reference_cc50df50f904a7f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc50df50f904a7f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce0cdc4911a4e7ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CE0CDC4911A4E7FF, GROUP_NAME, "count_rust_proxy_ce0cdc4911a4e7ff")]
    #[bench::empty(args = (0usize), setup = setup_rust_ce0cdc4911a4e7ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce0cdc4911a4e7ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce0cdc4911a4e7ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce0cdc4911a4e7ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce0cdc4911a4e7ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce0cdc4911a4e7ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce0cdc4911a4e7ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce0cdc4911a4e7ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce0cdc4911a4e7ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce0cdc4911a4e7ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce0cdc4911a4e7ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce0cdc4911a4e7ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce0cdc4911a4e7ff)]
    fn rust_ce0cdc4911a4e7ff(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce0cdc4911a4e7ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce0cdc4911a4e7ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE0CDC4911A4E7FF,
        GROUP_NAME,
        "count_rust_proxy_ce0cdc4911a4e7ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce0cdc4911a4e7ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce0cdc4911a4e7ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce0cdc4911a4e7ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce0cdc4911a4e7ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce0cdc4911a4e7ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce0cdc4911a4e7ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce0cdc4911a4e7ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce0cdc4911a4e7ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce0cdc4911a4e7ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce0cdc4911a4e7ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce0cdc4911a4e7ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce0cdc4911a4e7ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce0cdc4911a4e7ff)]
    fn reference_ce0cdc4911a4e7ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce0cdc4911a4e7ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6baf48516ba05f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6BAF48516BA05F4,
        GROUP_NAME,
        "count_rust_errortext_d6baf48516ba05f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6baf48516ba05f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6baf48516ba05f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6baf48516ba05f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6baf48516ba05f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6baf48516ba05f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6baf48516ba05f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6baf48516ba05f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6baf48516ba05f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6baf48516ba05f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6baf48516ba05f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6baf48516ba05f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6baf48516ba05f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6baf48516ba05f4)]
    fn rust_d6baf48516ba05f4(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6baf48516ba05f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6baf48516ba05f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6BAF48516BA05F4,
        GROUP_NAME,
        "count_rust_errortext_d6baf48516ba05f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6baf48516ba05f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6baf48516ba05f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6baf48516ba05f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6baf48516ba05f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6baf48516ba05f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6baf48516ba05f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6baf48516ba05f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6baf48516ba05f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6baf48516ba05f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6baf48516ba05f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6baf48516ba05f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6baf48516ba05f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6baf48516ba05f4)]
    fn reference_d6baf48516ba05f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6baf48516ba05f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de5755a3cf797fb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE5755A3CF797FB8,
        GROUP_NAME,
        "count_rust_plugins_de5755a3cf797fb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de5755a3cf797fb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de5755a3cf797fb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de5755a3cf797fb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de5755a3cf797fb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de5755a3cf797fb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de5755a3cf797fb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de5755a3cf797fb8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de5755a3cf797fb8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de5755a3cf797fb8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de5755a3cf797fb8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de5755a3cf797fb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de5755a3cf797fb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de5755a3cf797fb8)]
    fn rust_de5755a3cf797fb8(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de5755a3cf797fb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de5755a3cf797fb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE5755A3CF797FB8,
        GROUP_NAME,
        "count_rust_plugins_de5755a3cf797fb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de5755a3cf797fb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de5755a3cf797fb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de5755a3cf797fb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de5755a3cf797fb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de5755a3cf797fb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de5755a3cf797fb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de5755a3cf797fb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de5755a3cf797fb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de5755a3cf797fb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de5755a3cf797fb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de5755a3cf797fb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de5755a3cf797fb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de5755a3cf797fb8)]
    fn reference_de5755a3cf797fb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de5755a3cf797fb8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e26dab35e63c988d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E26DAB35E63C988D,
        GROUP_NAME,
        "count_pcre_module_build_version_d_e26dab35e63c988d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e26dab35e63c988d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e26dab35e63c988d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e26dab35e63c988d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e26dab35e63c988d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e26dab35e63c988d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e26dab35e63c988d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e26dab35e63c988d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e26dab35e63c988d)]
    #[bench::space_run(args = (8usize), setup = setup_native_e26dab35e63c988d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e26dab35e63c988d)]
    #[bench::alternating(args = (10usize), setup = setup_native_e26dab35e63c988d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e26dab35e63c988d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e26dab35e63c988d)]
    fn native_e26dab35e63c988d(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e26dab35e63c988d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e26dab35e63c988d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E26DAB35E63C988D,
        GROUP_NAME,
        "count_rust_module_build_version_d_e26dab35e63c988d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e26dab35e63c988d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e26dab35e63c988d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e26dab35e63c988d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e26dab35e63c988d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e26dab35e63c988d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e26dab35e63c988d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e26dab35e63c988d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e26dab35e63c988d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e26dab35e63c988d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e26dab35e63c988d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e26dab35e63c988d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e26dab35e63c988d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e26dab35e63c988d)]
    fn rust_e26dab35e63c988d(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e26dab35e63c988d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e26dab35e63c988d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E26DAB35E63C988D,
        GROUP_NAME,
        "count_rust_module_build_version_d_e26dab35e63c988d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e26dab35e63c988d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e26dab35e63c988d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e26dab35e63c988d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e26dab35e63c988d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e26dab35e63c988d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e26dab35e63c988d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e26dab35e63c988d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e26dab35e63c988d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e26dab35e63c988d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e26dab35e63c988d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e26dab35e63c988d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e26dab35e63c988d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e26dab35e63c988d)]
    fn reference_e26dab35e63c988d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e26dab35e63c988d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4b265b00afbda36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4B265B00AFBDA36,
        GROUP_NAME,
        "count_rust_pattern_e4b265b00afbda36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4b265b00afbda36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4b265b00afbda36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4b265b00afbda36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4b265b00afbda36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4b265b00afbda36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4b265b00afbda36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4b265b00afbda36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4b265b00afbda36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4b265b00afbda36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4b265b00afbda36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4b265b00afbda36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4b265b00afbda36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4b265b00afbda36)]
    fn rust_e4b265b00afbda36(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4b265b00afbda36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4b265b00afbda36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4B265B00AFBDA36,
        GROUP_NAME,
        "count_rust_pattern_e4b265b00afbda36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4b265b00afbda36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4b265b00afbda36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4b265b00afbda36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4b265b00afbda36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4b265b00afbda36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4b265b00afbda36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4b265b00afbda36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4b265b00afbda36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4b265b00afbda36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4b265b00afbda36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4b265b00afbda36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4b265b00afbda36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4b265b00afbda36)]
    fn reference_e4b265b00afbda36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4b265b00afbda36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e97fba3a901f661a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E97FBA3A901F661A,
        GROUP_NAME,
        "count_pcre_icu_version_d_e97fba3a901f661a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e97fba3a901f661a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e97fba3a901f661a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e97fba3a901f661a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e97fba3a901f661a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e97fba3a901f661a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e97fba3a901f661a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e97fba3a901f661a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e97fba3a901f661a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e97fba3a901f661a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e97fba3a901f661a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e97fba3a901f661a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e97fba3a901f661a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e97fba3a901f661a)]
    fn native_e97fba3a901f661a(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e97fba3a901f661a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e97fba3a901f661a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E97FBA3A901F661A,
        GROUP_NAME,
        "count_rust_icu_version_d_e97fba3a901f661a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e97fba3a901f661a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e97fba3a901f661a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e97fba3a901f661a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e97fba3a901f661a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e97fba3a901f661a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e97fba3a901f661a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e97fba3a901f661a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e97fba3a901f661a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e97fba3a901f661a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e97fba3a901f661a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e97fba3a901f661a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e97fba3a901f661a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e97fba3a901f661a)]
    fn rust_e97fba3a901f661a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e97fba3a901f661a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e97fba3a901f661a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E97FBA3A901F661A,
        GROUP_NAME,
        "count_rust_icu_version_d_e97fba3a901f661a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e97fba3a901f661a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e97fba3a901f661a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e97fba3a901f661a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e97fba3a901f661a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e97fba3a901f661a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e97fba3a901f661a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e97fba3a901f661a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e97fba3a901f661a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e97fba3a901f661a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e97fba3a901f661a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e97fba3a901f661a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e97fba3a901f661a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e97fba3a901f661a)]
    fn reference_e97fba3a901f661a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e97fba3a901f661a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c0e3a803883c8f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C0E3A803883C8F2,
        GROUP_NAME,
        "count_pcre_at_line_d_4c0e3a803883c8f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c0e3a803883c8f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c0e3a803883c8f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c0e3a803883c8f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c0e3a803883c8f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c0e3a803883c8f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c0e3a803883c8f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c0e3a803883c8f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c0e3a803883c8f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c0e3a803883c8f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c0e3a803883c8f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c0e3a803883c8f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c0e3a803883c8f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c0e3a803883c8f2)]
    fn native_4c0e3a803883c8f2(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c0e3a803883c8f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c0e3a803883c8f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C0E3A803883C8F2,
        GROUP_NAME,
        "count_rust_at_line_d_4c0e3a803883c8f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c0e3a803883c8f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c0e3a803883c8f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c0e3a803883c8f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c0e3a803883c8f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c0e3a803883c8f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c0e3a803883c8f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c0e3a803883c8f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c0e3a803883c8f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c0e3a803883c8f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c0e3a803883c8f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c0e3a803883c8f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c0e3a803883c8f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c0e3a803883c8f2)]
    fn rust_4c0e3a803883c8f2(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c0e3a803883c8f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c0e3a803883c8f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C0E3A803883C8F2,
        GROUP_NAME,
        "count_rust_at_line_d_4c0e3a803883c8f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c0e3a803883c8f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c0e3a803883c8f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c0e3a803883c8f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c0e3a803883c8f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c0e3a803883c8f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c0e3a803883c8f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c0e3a803883c8f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c0e3a803883c8f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c0e3a803883c8f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c0e3a803883c8f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c0e3a803883c8f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c0e3a803883c8f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c0e3a803883c8f2)]
    fn reference_4c0e3a803883c8f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c0e3a803883c8f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57815a355d00eab0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57815A355D00EAB0,
        GROUP_NAME,
        "count_pcre_fedora_linux_d_d_57815a355d00eab0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57815a355d00eab0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57815a355d00eab0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57815a355d00eab0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57815a355d00eab0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57815a355d00eab0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57815a355d00eab0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57815a355d00eab0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57815a355d00eab0)]
    #[bench::space_run(args = (8usize), setup = setup_native_57815a355d00eab0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57815a355d00eab0)]
    #[bench::alternating(args = (10usize), setup = setup_native_57815a355d00eab0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57815a355d00eab0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57815a355d00eab0)]
    fn native_57815a355d00eab0(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57815a355d00eab0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57815a355d00eab0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57815A355D00EAB0,
        GROUP_NAME,
        "count_rust_fedora_linux_d_d_57815a355d00eab0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57815a355d00eab0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57815a355d00eab0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57815a355d00eab0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57815a355d00eab0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57815a355d00eab0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57815a355d00eab0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57815a355d00eab0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57815a355d00eab0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57815a355d00eab0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57815a355d00eab0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57815a355d00eab0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57815a355d00eab0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57815a355d00eab0)]
    fn rust_57815a355d00eab0(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57815a355d00eab0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57815a355d00eab0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57815A355D00EAB0,
        GROUP_NAME,
        "count_rust_fedora_linux_d_d_57815a355d00eab0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57815a355d00eab0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57815a355d00eab0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57815a355d00eab0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57815a355d00eab0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57815a355d00eab0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57815a355d00eab0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57815a355d00eab0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57815a355d00eab0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57815a355d00eab0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57815a355d00eab0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57815a355d00eab0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57815a355d00eab0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57815a355d00eab0)]
    fn reference_57815a355d00eab0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57815a355d00eab0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08e0025441d5adad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_08E0025441D5ADAD, GROUP_NAME, "count_pcre_w_08e0025441d5adad")]
    #[bench::empty(args = (0usize), setup = setup_native_08e0025441d5adad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08e0025441d5adad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08e0025441d5adad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08e0025441d5adad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08e0025441d5adad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08e0025441d5adad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08e0025441d5adad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08e0025441d5adad)]
    #[bench::space_run(args = (8usize), setup = setup_native_08e0025441d5adad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08e0025441d5adad)]
    #[bench::alternating(args = (10usize), setup = setup_native_08e0025441d5adad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08e0025441d5adad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08e0025441d5adad)]
    fn native_08e0025441d5adad(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08e0025441d5adad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08e0025441d5adad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_08E0025441D5ADAD, GROUP_NAME, "count_rust_w_08e0025441d5adad")]
    #[bench::empty(args = (0usize), setup = setup_rust_08e0025441d5adad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08e0025441d5adad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08e0025441d5adad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08e0025441d5adad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08e0025441d5adad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08e0025441d5adad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08e0025441d5adad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08e0025441d5adad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08e0025441d5adad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08e0025441d5adad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08e0025441d5adad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08e0025441d5adad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08e0025441d5adad)]
    fn rust_08e0025441d5adad(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08e0025441d5adad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08e0025441d5adad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08E0025441D5ADAD,
        GROUP_NAME,
        "count_rust_w_08e0025441d5adad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08e0025441d5adad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08e0025441d5adad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08e0025441d5adad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08e0025441d5adad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08e0025441d5adad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08e0025441d5adad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08e0025441d5adad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08e0025441d5adad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08e0025441d5adad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08e0025441d5adad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08e0025441d5adad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08e0025441d5adad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08e0025441d5adad)]
    fn reference_08e0025441d5adad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08e0025441d5adad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e8edf6b6162008a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E8EDF6B6162008A,
        GROUP_NAME,
        "count_rust_data_property_property_s_3e8edf6b6162008a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e8edf6b6162008a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e8edf6b6162008a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e8edf6b6162008a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e8edf6b6162008a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e8edf6b6162008a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e8edf6b6162008a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e8edf6b6162008a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e8edf6b6162008a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e8edf6b6162008a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e8edf6b6162008a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e8edf6b6162008a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e8edf6b6162008a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e8edf6b6162008a)]
    fn rust_3e8edf6b6162008a(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e8edf6b6162008a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e8edf6b6162008a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E8EDF6B6162008A,
        GROUP_NAME,
        "count_rust_data_property_property_s_3e8edf6b6162008a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e8edf6b6162008a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e8edf6b6162008a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e8edf6b6162008a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e8edf6b6162008a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e8edf6b6162008a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e8edf6b6162008a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e8edf6b6162008a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e8edf6b6162008a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e8edf6b6162008a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e8edf6b6162008a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e8edf6b6162008a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e8edf6b6162008a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e8edf6b6162008a)]
    fn reference_3e8edf6b6162008a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e8edf6b6162008a"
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
                criterion::BenchmarkId::new(RUST_3D0CBA051BAD8308.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d0cba051bad8308(regime);
                    bencher.iter(|| rust_3d0cba051bad8308(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D0CBA051BAD8308.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d0cba051bad8308(regime);
                    bencher.iter(|| reference_3d0cba051bad8308(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F24C5E68167D878.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f24c5e68167d878(regime);
                    bencher.iter(|| rust_3f24c5e68167d878(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F24C5E68167D878.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f24c5e68167d878(regime);
                    bencher.iter(|| reference_3f24c5e68167d878(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4095886BF4F6BABE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4095886bf4f6babe(regime);
                    bencher.iter(|| native_4095886bf4f6babe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4095886BF4F6BABE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4095886bf4f6babe(regime);
                    bencher.iter(|| rust_4095886bf4f6babe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4095886BF4F6BABE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4095886bf4f6babe(regime);
                    bencher.iter(|| reference_4095886bf4f6babe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_432DEED55C2989E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_432deed55c2989e9(regime);
                    bencher.iter(|| native_432deed55c2989e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_432DEED55C2989E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_432deed55c2989e9(regime);
                    bencher.iter(|| rust_432deed55c2989e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_432DEED55C2989E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_432deed55c2989e9(regime);
                    bencher.iter(|| reference_432deed55c2989e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C5A15A1AAE2BE25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c5a15a1aae2be25(regime);
                    bencher.iter(|| rust_4c5a15a1aae2be25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C5A15A1AAE2BE25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c5a15a1aae2be25(regime);
                    bencher.iter(|| reference_4c5a15a1aae2be25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_503A01A516A9DAE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_503a01a516a9dae4(regime);
                    bencher.iter(|| rust_503a01a516a9dae4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_503A01A516A9DAE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_503a01a516a9dae4(regime);
                    bencher.iter(|| reference_503a01a516a9dae4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57EF074DAE2E513D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57ef074dae2e513d(regime);
                    bencher.iter(|| rust_57ef074dae2e513d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57EF074DAE2E513D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57ef074dae2e513d(regime);
                    bencher.iter(|| reference_57ef074dae2e513d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A1902E0FD691DBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a1902e0fd691dbc(regime);
                    bencher.iter(|| rust_5a1902e0fd691dbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A1902E0FD691DBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a1902e0fd691dbc(regime);
                    bencher.iter(|| reference_5a1902e0fd691dbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6191D118520199DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6191d118520199de(regime);
                    bencher.iter(|| rust_6191d118520199de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6191D118520199DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6191d118520199de(regime);
                    bencher.iter(|| reference_6191d118520199de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F4751390FCB153C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f4751390fcb153c(regime);
                    bencher.iter(|| rust_6f4751390fcb153c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F4751390FCB153C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f4751390fcb153c(regime);
                    bencher.iter(|| reference_6f4751390fcb153c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7133A99093D1B1B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7133a99093d1b1b1(regime);
                    bencher.iter(|| rust_7133a99093d1b1b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7133A99093D1B1B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7133a99093d1b1b1(regime);
                    bencher.iter(|| reference_7133a99093d1b1b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71D093E44EE736E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71d093e44ee736e3(regime);
                    bencher.iter(|| rust_71d093e44ee736e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71D093E44EE736E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71d093e44ee736e3(regime);
                    bencher.iter(|| reference_71d093e44ee736e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7851EA20C8CBBF52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7851ea20c8cbbf52(regime);
                    bencher.iter(|| rust_7851ea20c8cbbf52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7851EA20C8CBBF52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7851ea20c8cbbf52(regime);
                    bencher.iter(|| reference_7851ea20c8cbbf52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C44015B5FF6FAB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c44015b5ff6fab7(regime);
                    bencher.iter(|| rust_7c44015b5ff6fab7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C44015B5FF6FAB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c44015b5ff6fab7(regime);
                    bencher.iter(|| reference_7c44015b5ff6fab7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DCCDEDD8C3D83A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7dccdedd8c3d83a4(regime);
                    bencher.iter(|| rust_7dccdedd8c3d83a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DCCDEDD8C3D83A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7dccdedd8c3d83a4(regime);
                    bencher.iter(|| reference_7dccdedd8c3d83a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FFB4891D16ACFDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ffb4891d16acfdf(regime);
                    bencher.iter(|| rust_7ffb4891d16acfdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FFB4891D16ACFDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ffb4891d16acfdf(regime);
                    bencher.iter(|| reference_7ffb4891d16acfdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84EC8004A26763EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84ec8004a26763ec(regime);
                    bencher.iter(|| native_84ec8004a26763ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84EC8004A26763EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84ec8004a26763ec(regime);
                    bencher.iter(|| rust_84ec8004a26763ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84EC8004A26763EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84ec8004a26763ec(regime);
                    bencher.iter(|| reference_84ec8004a26763ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D5A14A826EEF442.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d5a14a826eef442(regime);
                    bencher.iter(|| rust_8d5a14a826eef442(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D5A14A826EEF442.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d5a14a826eef442(regime);
                    bencher.iter(|| reference_8d5a14a826eef442(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90EBC81F7B6768E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90ebc81f7b6768e8(regime);
                    bencher.iter(|| rust_90ebc81f7b6768e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90EBC81F7B6768E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90ebc81f7b6768e8(regime);
                    bencher.iter(|| reference_90ebc81f7b6768e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FEA8375F761AEBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9fea8375f761aebb(regime);
                    bencher.iter(|| rust_9fea8375f761aebb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FEA8375F761AEBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fea8375f761aebb(regime);
                    bencher.iter(|| reference_9fea8375f761aebb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2C4283C5A33B7D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2c4283c5a33b7d8(regime);
                    bencher.iter(|| native_a2c4283c5a33b7d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2C4283C5A33B7D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2c4283c5a33b7d8(regime);
                    bencher.iter(|| rust_a2c4283c5a33b7d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2C4283C5A33B7D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2c4283c5a33b7d8(regime);
                    bencher.iter(|| reference_a2c4283c5a33b7d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC50DF50F904A7F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc50df50f904a7f1(regime);
                    bencher.iter(|| rust_cc50df50f904a7f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC50DF50F904A7F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc50df50f904a7f1(regime);
                    bencher.iter(|| reference_cc50df50f904a7f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE0CDC4911A4E7FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce0cdc4911a4e7ff(regime);
                    bencher.iter(|| rust_ce0cdc4911a4e7ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE0CDC4911A4E7FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce0cdc4911a4e7ff(regime);
                    bencher.iter(|| reference_ce0cdc4911a4e7ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6BAF48516BA05F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6baf48516ba05f4(regime);
                    bencher.iter(|| rust_d6baf48516ba05f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6BAF48516BA05F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6baf48516ba05f4(regime);
                    bencher.iter(|| reference_d6baf48516ba05f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE5755A3CF797FB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de5755a3cf797fb8(regime);
                    bencher.iter(|| rust_de5755a3cf797fb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE5755A3CF797FB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de5755a3cf797fb8(regime);
                    bencher.iter(|| reference_de5755a3cf797fb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E26DAB35E63C988D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e26dab35e63c988d(regime);
                    bencher.iter(|| native_e26dab35e63c988d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E26DAB35E63C988D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e26dab35e63c988d(regime);
                    bencher.iter(|| rust_e26dab35e63c988d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E26DAB35E63C988D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e26dab35e63c988d(regime);
                    bencher.iter(|| reference_e26dab35e63c988d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4B265B00AFBDA36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4b265b00afbda36(regime);
                    bencher.iter(|| rust_e4b265b00afbda36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4B265B00AFBDA36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4b265b00afbda36(regime);
                    bencher.iter(|| reference_e4b265b00afbda36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E97FBA3A901F661A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e97fba3a901f661a(regime);
                    bencher.iter(|| native_e97fba3a901f661a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E97FBA3A901F661A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e97fba3a901f661a(regime);
                    bencher.iter(|| rust_e97fba3a901f661a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E97FBA3A901F661A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e97fba3a901f661a(regime);
                    bencher.iter(|| reference_e97fba3a901f661a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C0E3A803883C8F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c0e3a803883c8f2(regime);
                    bencher.iter(|| native_4c0e3a803883c8f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C0E3A803883C8F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c0e3a803883c8f2(regime);
                    bencher.iter(|| rust_4c0e3a803883c8f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C0E3A803883C8F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c0e3a803883c8f2(regime);
                    bencher.iter(|| reference_4c0e3a803883c8f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57815A355D00EAB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57815a355d00eab0(regime);
                    bencher.iter(|| native_57815a355d00eab0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57815A355D00EAB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57815a355d00eab0(regime);
                    bencher.iter(|| rust_57815a355d00eab0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57815A355D00EAB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57815a355d00eab0(regime);
                    bencher.iter(|| reference_57815a355d00eab0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08E0025441D5ADAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08e0025441d5adad(regime);
                    bencher.iter(|| native_08e0025441d5adad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08E0025441D5ADAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08e0025441d5adad(regime);
                    bencher.iter(|| rust_08e0025441d5adad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08E0025441D5ADAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08e0025441d5adad(regime);
                    bencher.iter(|| reference_08e0025441d5adad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E8EDF6B6162008A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e8edf6b6162008a(regime);
                    bencher.iter(|| rust_3e8edf6b6162008a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E8EDF6B6162008A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e8edf6b6162008a(regime);
                    bencher.iter(|| reference_3e8edf6b6162008a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_3D0CBA051BAD8308 , REFERENCE_3D0CBA051BAD8308 , RUST_3F24C5E68167D878 , REFERENCE_3F24C5E68167D878 , NATIVE_4095886BF4F6BABE , RUST_4095886BF4F6BABE , REFERENCE_4095886BF4F6BABE , NATIVE_432DEED55C2989E9 , RUST_432DEED55C2989E9 , REFERENCE_432DEED55C2989E9 , RUST_4C5A15A1AAE2BE25 , REFERENCE_4C5A15A1AAE2BE25 , RUST_503A01A516A9DAE4 , REFERENCE_503A01A516A9DAE4 , RUST_57EF074DAE2E513D , REFERENCE_57EF074DAE2E513D , RUST_5A1902E0FD691DBC , REFERENCE_5A1902E0FD691DBC , RUST_6191D118520199DE , REFERENCE_6191D118520199DE , RUST_6F4751390FCB153C , REFERENCE_6F4751390FCB153C , RUST_7133A99093D1B1B1 , REFERENCE_7133A99093D1B1B1 , RUST_71D093E44EE736E3 , REFERENCE_71D093E44EE736E3 , RUST_7851EA20C8CBBF52 , REFERENCE_7851EA20C8CBBF52 , RUST_7C44015B5FF6FAB7 , REFERENCE_7C44015B5FF6FAB7 , RUST_7DCCDEDD8C3D83A4 , REFERENCE_7DCCDEDD8C3D83A4 , RUST_7FFB4891D16ACFDF , REFERENCE_7FFB4891D16ACFDF , NATIVE_84EC8004A26763EC , RUST_84EC8004A26763EC , REFERENCE_84EC8004A26763EC , RUST_8D5A14A826EEF442 , REFERENCE_8D5A14A826EEF442 , RUST_90EBC81F7B6768E8 , REFERENCE_90EBC81F7B6768E8 , RUST_9FEA8375F761AEBB , REFERENCE_9FEA8375F761AEBB , NATIVE_A2C4283C5A33B7D8 , RUST_A2C4283C5A33B7D8 , REFERENCE_A2C4283C5A33B7D8 , RUST_CC50DF50F904A7F1 , REFERENCE_CC50DF50F904A7F1 , RUST_CE0CDC4911A4E7FF , REFERENCE_CE0CDC4911A4E7FF , RUST_D6BAF48516BA05F4 , REFERENCE_D6BAF48516BA05F4 , RUST_DE5755A3CF797FB8 , REFERENCE_DE5755A3CF797FB8 , NATIVE_E26DAB35E63C988D , RUST_E26DAB35E63C988D , REFERENCE_E26DAB35E63C988D , RUST_E4B265B00AFBDA36 , REFERENCE_E4B265B00AFBDA36 , NATIVE_E97FBA3A901F661A , RUST_E97FBA3A901F661A , REFERENCE_E97FBA3A901F661A , NATIVE_4C0E3A803883C8F2 , RUST_4C0E3A803883C8F2 , REFERENCE_4C0E3A803883C8F2 , NATIVE_57815A355D00EAB0 , RUST_57815A355D00EAB0 , REFERENCE_57815A355D00EAB0 , NATIVE_08E0025441D5ADAD , RUST_08E0025441D5ADAD , REFERENCE_08E0025441D5ADAD , RUST_3E8EDF6B6162008A , REFERENCE_3E8EDF6B6162008A] , } , } ,);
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
