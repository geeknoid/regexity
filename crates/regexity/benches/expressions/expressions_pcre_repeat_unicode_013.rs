//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_013";
regexity::regex!(Native0, " [(] ( [^)]+ ) [)] ", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, " [(] ( [^)]+ ) [)] ", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "  <  ( [^>]+ )  >  ", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "  <  ( [^>]+ )  >  ", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, " [/] ( [^/]+ ) [/] ", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, " [/] ( [^/]+ ) [/] ", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, " [{] ( [^}]+ ) [}] ", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, " [{] ( [^}]+ ) [}] ", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, " ( [\\w\\d]+ ) ", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, " ( [\\w\\d]+ ) ", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "#!/usr/bin/env (ruby.*)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "#!/usr/bin/env (ruby.*)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, " ( [-+]? \\d+ ) \\s", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, " ( [-+]? \\d+ ) \\s", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "<img ([^>]+?)[\\/ ]*>", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "<img ([^>]+?)[\\/ ]*>", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\{([\\w\\:]+?)\\??\\}", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\{([\\w\\:]+?)\\??\\}", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "<a(.+?)href=\\\"(.+?)\\\"(.*?)>(.+?)<\\/a>",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "<a(.+?)href=\\\"(.+?)\\\"(.*?)>(.+?)<\\/a>",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "<input name=\"(.+?)\" type=\"hidden\" value=\"(.+?)\">",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "<input name=\"(.+?)\" type=\"hidden\" value=\"(.+?)\">",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "tolower\\(Id\\) eq '(.+?)'", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "tolower\\(Id\\) eq '(.+?)'", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\{unwrap\\}(.+?)\\{/unwrap\\}", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\{unwrap\\}(.+?)\\{/unwrap\\}", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "ALTER TABLE (.+?) ", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "ALTER TABLE (.+?) ", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "<category>(.+?)<\\/category>", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "<category>(.+?)<\\/category>", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\{(\\w+?)\\?\\}", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\{(\\w+?)\\?\\}", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "VERSION = '(.+?)'", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "VERSION = '(.+?)'", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "<title>(.+?)<\\/title>", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "<title>(.+?)<\\/title>", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "type=\"module\" src=\"(.+?)\"", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "type=\"module\" src=\"(.+?)\"", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "<([a-z0-9]+)[^a-z0-9]", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "<([a-z0-9]+)[^a-z0-9]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\$([a-z_]+)\\s", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\$([a-z_]+)\\s", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "bytes, ([0-9.]+)\\sms\\s+.*\\n.*\\n.*:\\s+([0-9.]+)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "bytes, ([0-9.]+)\\sms\\s+.*\\n.*\\n.*:\\s+([0-9.]+)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\{([a-z0-9]+)\\}([^{]*)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\{([a-z0-9]+)\\}([^{]*)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\(Mobile; ALCATEL([A-Za-z0-9\\-]+); rv:[^\\)]{1,200}\\) Gecko/[^\\/]{1,200} Firefox/[^\\/]{1,200} KaiOS/",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\(Mobile; ALCATEL([A-Za-z0-9\\-]+); rv:[^\\)]{1,200}\\) Gecko/[^\\/]{1,200} Firefox/[^\\/]{1,200} KaiOS/",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\((\\d+)(,(\\d+))\\)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\((\\d+)(,(\\d+))\\)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "wp-image-(\\d+)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "wp-image-(\\d+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "suffix=([^&]+)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "suffix=([^&]+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "symbol=([^; ]+)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "symbol=([^; ]+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "Content-length: (\\d+)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "Content-length: (\\d+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "DEFERRABLE INITIALLY (\\w+)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "DEFERRABLE INITIALLY (\\w+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "database=(\\d+)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "database=(\\d+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "GNU Wget 1\\.(\\d+)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "GNU Wget 1\\.(\\d+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 153usize,
        id: "02453122f6ff2d4d",
        pattern: " [(] ( [^)]+ ) [)] ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Variables/ProhibitEvilVariables.pm",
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
        index: 86usize,
        id: "249f1fe025d60117",
        pattern: "  <  ( [^>]+ )  >  ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Variables/ProhibitEvilVariables.pm",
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
        index: 158usize,
        id: "67601983b3297ab4",
        pattern: " [/] ( [^/]+ ) [/] ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Modules/ProhibitEvilModules.pm",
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
        index: 163usize,
        id: "aeba995554d39f80",
        pattern: " [{] ( [^}]+ ) [}] ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Modules/ProhibitEvilModules.pm",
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
        index: 94usize,
        id: "b57aa57acd065f1a",
        pattern: " ( [\\w\\d]+ ) ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Theme.pm",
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
        index: 302usize,
        id: "13386d491581352d",
        pattern: "#!/usr/bin/env (ruby.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/railties/lib/rails/generators/app_base.rb",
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
        index: 93usize,
        id: "131b19d13945b323",
        pattern: " ( [-+]? \\d+ ) \\s",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitUnusedCapture.pm",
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
        index: 4400usize,
        id: "28a0798ff56e9dd6",
        pattern: "<img ([^>]+?)[\\/ ]*>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/media.php",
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
        index: 8465usize,
        id: "34d1e51ebe97a3a3",
        pattern: "\\{([\\w\\:]+?)\\??\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Routing/RouteUri.php",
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
        index: 4350usize,
        id: "33474760a20242cf",
        pattern: "<a(.+?)href=\\\"(.+?)\\\"(.*?)>(.+?)<\\/a>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/deprecated.php",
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
        index: 4404usize,
        id: "61289ae75e8fa308",
        pattern: "<input name=\"(.+?)\" type=\"hidden\" value=\"(.+?)\">",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/password/drivers/domainfactory.php",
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
        index: 13816usize,
        id: "01c2f2ba5d20696a",
        pattern: "tolower\\(Id\\) eq '(.+?)'",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/api/nuget_project_packages.rb",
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
        index: 8541usize,
        id: "6df46512004dd053",
        pattern: "\\{unwrap\\}(.+?)\\{/unwrap\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/helpers/text_helper.php",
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
        index: 4585usize,
        id: "9130fefd4f5144a0",
        pattern: "ALTER TABLE (.+?) ",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/PrestaShopBundle/Command/UpdateSchemaCommand.php",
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
        index: 4381usize,
        id: "9616e95acbb86847",
        pattern: "<category>(.+?)<\\/category>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/functions.php",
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
        index: 8475usize,
        id: "ab81e54af7559658",
        pattern: "\\{(\\w+?)\\?\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Routing/Route.php",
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
        index: 5225usize,
        id: "c79f5e74d8b35329",
        pattern: "VERSION = '(.+?)'",
        engine: "Ruby Onigmo",
        url: "https://github.com/sinatra/sinatra/blob/cb22afd7902b566b6eaba6c4ea89739494a65d12/Rakefile",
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
        index: 4476usize,
        id: "cacf6bfe3bda28f7",
        pattern: "<title>(.+?)<\\/title>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/functions.php",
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
        index: 13829usize,
        id: "dce6e2ede47647fe",
        pattern: "type=\"module\" src=\"(.+?)\"",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Administration/Framework/SystemCheck/AdministrationReadinessCheck.php",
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
        index: 4259usize,
        id: "611d4abccdfb926f",
        pattern: "<([a-z0-9]+)[^a-z0-9]",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/filter/src/Plugin/Filter/FilterHtml.php",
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
        index: 6258usize,
        id: "6ba7744f64fb0a61",
        pattern: "\\$([a-z_]+)\\s",
        engine: "Perl Regexp",
        url: "https://github.com/tokuhirom/Minilla/blob/422453438178b3cbbd5a8b9146e586ad6c2e74c5/lib/Minilla/Profile/Base.pm",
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
        index: 13128usize,
        id: "af8aa2c11dcbd297",
        pattern: "bytes, ([0-9.]+)\\sms\\s+.*\\n.*\\n.*:\\s+([0-9.]+)",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/FPing.pm",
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
        index: 8472usize,
        id: "d125a5d35112c7c3",
        pattern: "\\{([a-z0-9]+)\\}([^{]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/contacts/edit.php",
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
        index: 6511usize,
        id: "77af9c2b1682f49d",
        pattern: "\\(Mobile; ALCATEL([A-Za-z0-9\\-]+); rv:[^\\)]{1,200}\\) Gecko/[^\\/]{1,200} Firefox/[^\\/]{1,200} KaiOS/",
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
        index: 6395usize,
        id: "7061d400effb6e4f",
        pattern: "\\((\\d+)(,(\\d+))\\)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/abstract_adapter.rb",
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
        index: 13918usize,
        id: "10607ec8bce25397",
        pattern: "wp-image-(\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/blocks/image.php",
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
        index: 13782usize,
        id: "1213bb0ce5cd8091",
        pattern: "suffix=([^&]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/GeoIp2/GeoIP2AutoUpdater.php",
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
        index: 13787usize,
        id: "184eef06120089e1",
        pattern: "symbol=([^; ]+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/bin/bp_process_gadfly",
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
        index: 4781usize,
        id: "1eee5c160f0429b1",
        pattern: "Content-length: (\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/lib/Mail/SpamAssassin/Client.pm",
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
        index: 4795usize,
        id: "20a78c2f8f09fd91",
        pattern: "DEFERRABLE INITIALLY (\\w+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/sqlite3_adapter.rb",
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
        index: 13191usize,
        id: "3112c9e2ed754471",
        pattern: "database=(\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Session/drivers/Session_redis_driver.php",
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
        index: 4859usize,
        id: "312a4344074fb651",
        pattern: "GNU Wget 1\\.(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tinyish/Wget.pm",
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
    fn setup_rust_02453122f6ff2d4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02453122F6FF2D4D,
        GROUP_NAME,
        "count_rust_pattern_02453122f6ff2d4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02453122f6ff2d4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02453122f6ff2d4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02453122f6ff2d4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02453122f6ff2d4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02453122f6ff2d4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02453122f6ff2d4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02453122f6ff2d4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02453122f6ff2d4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02453122f6ff2d4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02453122f6ff2d4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02453122f6ff2d4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02453122f6ff2d4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02453122f6ff2d4d)]
    fn rust_02453122f6ff2d4d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02453122f6ff2d4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02453122f6ff2d4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02453122F6FF2D4D,
        GROUP_NAME,
        "count_rust_pattern_02453122f6ff2d4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02453122f6ff2d4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02453122f6ff2d4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02453122f6ff2d4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02453122f6ff2d4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02453122f6ff2d4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02453122f6ff2d4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02453122f6ff2d4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02453122f6ff2d4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02453122f6ff2d4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02453122f6ff2d4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02453122f6ff2d4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02453122f6ff2d4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02453122f6ff2d4d)]
    fn reference_02453122f6ff2d4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02453122f6ff2d4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_249f1fe025d60117(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_249F1FE025D60117,
        GROUP_NAME,
        "count_rust_pattern_249f1fe025d60117"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_249f1fe025d60117)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_249f1fe025d60117)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_249f1fe025d60117)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_249f1fe025d60117)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_249f1fe025d60117)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_249f1fe025d60117)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_249f1fe025d60117)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_249f1fe025d60117)]
    #[bench::space_run(args = (8usize), setup = setup_rust_249f1fe025d60117)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_249f1fe025d60117)]
    #[bench::alternating(args = (10usize), setup = setup_rust_249f1fe025d60117)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_249f1fe025d60117)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_249f1fe025d60117)]
    fn rust_249f1fe025d60117(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_249f1fe025d60117"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_249f1fe025d60117(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_249F1FE025D60117,
        GROUP_NAME,
        "count_rust_pattern_249f1fe025d60117"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_249f1fe025d60117)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_249f1fe025d60117)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_249f1fe025d60117)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_249f1fe025d60117)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_249f1fe025d60117)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_249f1fe025d60117)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_249f1fe025d60117)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_249f1fe025d60117)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_249f1fe025d60117)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_249f1fe025d60117)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_249f1fe025d60117)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_249f1fe025d60117)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_249f1fe025d60117)]
    fn reference_249f1fe025d60117(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_249f1fe025d60117"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67601983b3297ab4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67601983B3297AB4,
        GROUP_NAME,
        "count_rust_pattern_67601983b3297ab4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67601983b3297ab4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67601983b3297ab4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67601983b3297ab4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67601983b3297ab4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67601983b3297ab4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67601983b3297ab4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67601983b3297ab4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67601983b3297ab4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67601983b3297ab4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67601983b3297ab4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67601983b3297ab4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67601983b3297ab4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67601983b3297ab4)]
    fn rust_67601983b3297ab4(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67601983b3297ab4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67601983b3297ab4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67601983B3297AB4,
        GROUP_NAME,
        "count_rust_pattern_67601983b3297ab4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67601983b3297ab4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67601983b3297ab4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67601983b3297ab4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67601983b3297ab4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67601983b3297ab4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67601983b3297ab4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67601983b3297ab4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67601983b3297ab4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67601983b3297ab4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67601983b3297ab4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67601983b3297ab4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67601983b3297ab4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67601983b3297ab4)]
    fn reference_67601983b3297ab4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67601983b3297ab4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aeba995554d39f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AEBA995554D39F80,
        GROUP_NAME,
        "count_rust_pattern_aeba995554d39f80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aeba995554d39f80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aeba995554d39f80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aeba995554d39f80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aeba995554d39f80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aeba995554d39f80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aeba995554d39f80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aeba995554d39f80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aeba995554d39f80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aeba995554d39f80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aeba995554d39f80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aeba995554d39f80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aeba995554d39f80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aeba995554d39f80)]
    fn rust_aeba995554d39f80(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aeba995554d39f80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aeba995554d39f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEBA995554D39F80,
        GROUP_NAME,
        "count_rust_pattern_aeba995554d39f80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aeba995554d39f80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aeba995554d39f80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aeba995554d39f80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aeba995554d39f80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aeba995554d39f80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aeba995554d39f80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aeba995554d39f80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aeba995554d39f80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aeba995554d39f80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aeba995554d39f80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aeba995554d39f80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aeba995554d39f80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aeba995554d39f80)]
    fn reference_aeba995554d39f80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aeba995554d39f80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b57aa57acd065f1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B57AA57ACD065F1A, GROUP_NAME, "count_pcre_w_d_b57aa57acd065f1a")]
    #[bench::empty(args = (0usize), setup = setup_native_b57aa57acd065f1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b57aa57acd065f1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b57aa57acd065f1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b57aa57acd065f1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b57aa57acd065f1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b57aa57acd065f1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b57aa57acd065f1a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b57aa57acd065f1a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b57aa57acd065f1a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b57aa57acd065f1a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b57aa57acd065f1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b57aa57acd065f1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b57aa57acd065f1a)]
    fn native_b57aa57acd065f1a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b57aa57acd065f1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b57aa57acd065f1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B57AA57ACD065F1A, GROUP_NAME, "count_rust_w_d_b57aa57acd065f1a")]
    #[bench::empty(args = (0usize), setup = setup_rust_b57aa57acd065f1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b57aa57acd065f1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b57aa57acd065f1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b57aa57acd065f1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b57aa57acd065f1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b57aa57acd065f1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b57aa57acd065f1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b57aa57acd065f1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b57aa57acd065f1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b57aa57acd065f1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b57aa57acd065f1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b57aa57acd065f1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b57aa57acd065f1a)]
    fn rust_b57aa57acd065f1a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b57aa57acd065f1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b57aa57acd065f1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B57AA57ACD065F1A,
        GROUP_NAME,
        "count_rust_w_d_b57aa57acd065f1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b57aa57acd065f1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b57aa57acd065f1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b57aa57acd065f1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b57aa57acd065f1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b57aa57acd065f1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b57aa57acd065f1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b57aa57acd065f1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b57aa57acd065f1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b57aa57acd065f1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b57aa57acd065f1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b57aa57acd065f1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b57aa57acd065f1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b57aa57acd065f1a)]
    fn reference_b57aa57acd065f1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b57aa57acd065f1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_13386d491581352d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_13386D491581352D,
        GROUP_NAME,
        "count_rust_usr_bin_env_ruby_13386d491581352d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_13386d491581352d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_13386d491581352d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_13386d491581352d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_13386d491581352d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_13386d491581352d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_13386d491581352d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_13386d491581352d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_13386d491581352d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_13386d491581352d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_13386d491581352d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_13386d491581352d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_13386d491581352d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_13386d491581352d)]
    fn rust_13386d491581352d(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_13386d491581352d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13386d491581352d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13386D491581352D,
        GROUP_NAME,
        "count_rust_usr_bin_env_ruby_13386d491581352d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13386d491581352d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13386d491581352d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13386d491581352d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13386d491581352d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13386d491581352d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13386d491581352d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13386d491581352d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13386d491581352d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13386d491581352d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13386d491581352d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13386d491581352d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13386d491581352d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13386d491581352d)]
    fn reference_13386d491581352d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13386d491581352d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_131b19d13945b323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_131B19D13945B323, GROUP_NAME, "count_pcre_d_s_131b19d13945b323")]
    #[bench::empty(args = (0usize), setup = setup_native_131b19d13945b323)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_131b19d13945b323)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_131b19d13945b323)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_131b19d13945b323)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_131b19d13945b323)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_131b19d13945b323)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_131b19d13945b323)]
    #[bench::zero_run(args = (7usize), setup = setup_native_131b19d13945b323)]
    #[bench::space_run(args = (8usize), setup = setup_native_131b19d13945b323)]
    #[bench::newline_run(args = (9usize), setup = setup_native_131b19d13945b323)]
    #[bench::alternating(args = (10usize), setup = setup_native_131b19d13945b323)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_131b19d13945b323)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_131b19d13945b323)]
    fn native_131b19d13945b323(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_131b19d13945b323"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_131b19d13945b323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_131B19D13945B323, GROUP_NAME, "count_rust_d_s_131b19d13945b323")]
    #[bench::empty(args = (0usize), setup = setup_rust_131b19d13945b323)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_131b19d13945b323)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_131b19d13945b323)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_131b19d13945b323)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_131b19d13945b323)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_131b19d13945b323)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_131b19d13945b323)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_131b19d13945b323)]
    #[bench::space_run(args = (8usize), setup = setup_rust_131b19d13945b323)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_131b19d13945b323)]
    #[bench::alternating(args = (10usize), setup = setup_rust_131b19d13945b323)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_131b19d13945b323)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_131b19d13945b323)]
    fn rust_131b19d13945b323(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_131b19d13945b323"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_131b19d13945b323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_131B19D13945B323,
        GROUP_NAME,
        "count_rust_d_s_131b19d13945b323"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_131b19d13945b323)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_131b19d13945b323)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_131b19d13945b323)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_131b19d13945b323)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_131b19d13945b323)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_131b19d13945b323)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_131b19d13945b323)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_131b19d13945b323)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_131b19d13945b323)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_131b19d13945b323)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_131b19d13945b323)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_131b19d13945b323)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_131b19d13945b323)]
    fn reference_131b19d13945b323(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_131b19d13945b323"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28a0798ff56e9dd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_28A0798FF56E9DD6, GROUP_NAME, "count_rust_img_28a0798ff56e9dd6")]
    #[bench::empty(args = (0usize), setup = setup_rust_28a0798ff56e9dd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28a0798ff56e9dd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28a0798ff56e9dd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28a0798ff56e9dd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28a0798ff56e9dd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28a0798ff56e9dd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28a0798ff56e9dd6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28a0798ff56e9dd6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28a0798ff56e9dd6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28a0798ff56e9dd6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28a0798ff56e9dd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28a0798ff56e9dd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28a0798ff56e9dd6)]
    fn rust_28a0798ff56e9dd6(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28a0798ff56e9dd6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28a0798ff56e9dd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28A0798FF56E9DD6,
        GROUP_NAME,
        "count_rust_img_28a0798ff56e9dd6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28a0798ff56e9dd6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28a0798ff56e9dd6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28a0798ff56e9dd6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28a0798ff56e9dd6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28a0798ff56e9dd6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28a0798ff56e9dd6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28a0798ff56e9dd6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28a0798ff56e9dd6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28a0798ff56e9dd6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28a0798ff56e9dd6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28a0798ff56e9dd6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28a0798ff56e9dd6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28a0798ff56e9dd6)]
    fn reference_28a0798ff56e9dd6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28a0798ff56e9dd6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34d1e51ebe97a3a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_34D1E51EBE97A3A3, GROUP_NAME, "count_pcre_w_34d1e51ebe97a3a3")]
    #[bench::empty(args = (0usize), setup = setup_native_34d1e51ebe97a3a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34d1e51ebe97a3a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34d1e51ebe97a3a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34d1e51ebe97a3a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34d1e51ebe97a3a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34d1e51ebe97a3a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34d1e51ebe97a3a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34d1e51ebe97a3a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_34d1e51ebe97a3a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34d1e51ebe97a3a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_34d1e51ebe97a3a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34d1e51ebe97a3a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34d1e51ebe97a3a3)]
    fn native_34d1e51ebe97a3a3(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34d1e51ebe97a3a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34d1e51ebe97a3a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_34D1E51EBE97A3A3, GROUP_NAME, "count_rust_w_34d1e51ebe97a3a3")]
    #[bench::empty(args = (0usize), setup = setup_rust_34d1e51ebe97a3a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34d1e51ebe97a3a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34d1e51ebe97a3a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34d1e51ebe97a3a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34d1e51ebe97a3a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34d1e51ebe97a3a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34d1e51ebe97a3a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34d1e51ebe97a3a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34d1e51ebe97a3a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34d1e51ebe97a3a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34d1e51ebe97a3a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34d1e51ebe97a3a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34d1e51ebe97a3a3)]
    fn rust_34d1e51ebe97a3a3(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34d1e51ebe97a3a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34d1e51ebe97a3a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34D1E51EBE97A3A3,
        GROUP_NAME,
        "count_rust_w_34d1e51ebe97a3a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34d1e51ebe97a3a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34d1e51ebe97a3a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34d1e51ebe97a3a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34d1e51ebe97a3a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34d1e51ebe97a3a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34d1e51ebe97a3a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34d1e51ebe97a3a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34d1e51ebe97a3a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34d1e51ebe97a3a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34d1e51ebe97a3a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34d1e51ebe97a3a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34d1e51ebe97a3a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34d1e51ebe97a3a3)]
    fn reference_34d1e51ebe97a3a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34d1e51ebe97a3a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33474760a20242cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33474760A20242CF,
        GROUP_NAME,
        "count_rust_a_href_a_33474760a20242cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33474760a20242cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33474760a20242cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33474760a20242cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33474760a20242cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33474760a20242cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33474760a20242cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33474760a20242cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33474760a20242cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33474760a20242cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33474760a20242cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33474760a20242cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33474760a20242cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33474760a20242cf)]
    fn rust_33474760a20242cf(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33474760a20242cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33474760a20242cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33474760A20242CF,
        GROUP_NAME,
        "count_rust_a_href_a_33474760a20242cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33474760a20242cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33474760a20242cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33474760a20242cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33474760a20242cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33474760a20242cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33474760a20242cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33474760a20242cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33474760a20242cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33474760a20242cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33474760a20242cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33474760a20242cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33474760a20242cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33474760a20242cf)]
    fn reference_33474760a20242cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33474760a20242cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61289ae75e8fa308(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61289AE75E8FA308,
        GROUP_NAME,
        "count_rust_input_name_type_hidden_61289ae75e8fa308"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61289ae75e8fa308)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61289ae75e8fa308)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61289ae75e8fa308)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61289ae75e8fa308)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61289ae75e8fa308)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61289ae75e8fa308)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61289ae75e8fa308)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61289ae75e8fa308)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61289ae75e8fa308)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61289ae75e8fa308)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61289ae75e8fa308)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61289ae75e8fa308)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61289ae75e8fa308)]
    fn rust_61289ae75e8fa308(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61289ae75e8fa308"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61289ae75e8fa308(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61289AE75E8FA308,
        GROUP_NAME,
        "count_rust_input_name_type_hidden_61289ae75e8fa308"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61289ae75e8fa308)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61289ae75e8fa308)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61289ae75e8fa308)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61289ae75e8fa308)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61289ae75e8fa308)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61289ae75e8fa308)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61289ae75e8fa308)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61289ae75e8fa308)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61289ae75e8fa308)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61289ae75e8fa308)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61289ae75e8fa308)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61289ae75e8fa308)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61289ae75e8fa308)]
    fn reference_61289ae75e8fa308(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61289ae75e8fa308"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_01c2f2ba5d20696a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_01C2F2BA5D20696A,
        GROUP_NAME,
        "count_rust_tolower_id_eq_01c2f2ba5d20696a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_01c2f2ba5d20696a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_01c2f2ba5d20696a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_01c2f2ba5d20696a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_01c2f2ba5d20696a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_01c2f2ba5d20696a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_01c2f2ba5d20696a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_01c2f2ba5d20696a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_01c2f2ba5d20696a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_01c2f2ba5d20696a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_01c2f2ba5d20696a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_01c2f2ba5d20696a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_01c2f2ba5d20696a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_01c2f2ba5d20696a)]
    fn rust_01c2f2ba5d20696a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_01c2f2ba5d20696a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01c2f2ba5d20696a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01C2F2BA5D20696A,
        GROUP_NAME,
        "count_rust_tolower_id_eq_01c2f2ba5d20696a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01c2f2ba5d20696a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01c2f2ba5d20696a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01c2f2ba5d20696a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01c2f2ba5d20696a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01c2f2ba5d20696a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01c2f2ba5d20696a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01c2f2ba5d20696a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01c2f2ba5d20696a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01c2f2ba5d20696a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01c2f2ba5d20696a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01c2f2ba5d20696a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01c2f2ba5d20696a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01c2f2ba5d20696a)]
    fn reference_01c2f2ba5d20696a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01c2f2ba5d20696a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6df46512004dd053(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6DF46512004DD053,
        GROUP_NAME,
        "count_rust_unwrap_unwrap_6df46512004dd053"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6df46512004dd053)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6df46512004dd053)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6df46512004dd053)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6df46512004dd053)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6df46512004dd053)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6df46512004dd053)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6df46512004dd053)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6df46512004dd053)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6df46512004dd053)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6df46512004dd053)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6df46512004dd053)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6df46512004dd053)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6df46512004dd053)]
    fn rust_6df46512004dd053(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6df46512004dd053"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6df46512004dd053(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DF46512004DD053,
        GROUP_NAME,
        "count_rust_unwrap_unwrap_6df46512004dd053"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6df46512004dd053)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6df46512004dd053)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6df46512004dd053)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6df46512004dd053)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6df46512004dd053)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6df46512004dd053)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6df46512004dd053)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6df46512004dd053)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6df46512004dd053)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6df46512004dd053)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6df46512004dd053)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6df46512004dd053)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6df46512004dd053)]
    fn reference_6df46512004dd053(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6df46512004dd053"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9130fefd4f5144a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9130FEFD4F5144A0,
        GROUP_NAME,
        "count_rust_alter_table_9130fefd4f5144a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9130fefd4f5144a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9130fefd4f5144a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9130fefd4f5144a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9130fefd4f5144a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9130fefd4f5144a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9130fefd4f5144a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9130fefd4f5144a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9130fefd4f5144a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9130fefd4f5144a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9130fefd4f5144a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9130fefd4f5144a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9130fefd4f5144a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9130fefd4f5144a0)]
    fn rust_9130fefd4f5144a0(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9130fefd4f5144a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9130fefd4f5144a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9130FEFD4F5144A0,
        GROUP_NAME,
        "count_rust_alter_table_9130fefd4f5144a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9130fefd4f5144a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9130fefd4f5144a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9130fefd4f5144a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9130fefd4f5144a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9130fefd4f5144a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9130fefd4f5144a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9130fefd4f5144a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9130fefd4f5144a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9130fefd4f5144a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9130fefd4f5144a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9130fefd4f5144a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9130fefd4f5144a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9130fefd4f5144a0)]
    fn reference_9130fefd4f5144a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9130fefd4f5144a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9616e95acbb86847(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9616E95ACBB86847,
        GROUP_NAME,
        "count_rust_category_category_9616e95acbb86847"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9616e95acbb86847)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9616e95acbb86847)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9616e95acbb86847)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9616e95acbb86847)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9616e95acbb86847)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9616e95acbb86847)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9616e95acbb86847)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9616e95acbb86847)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9616e95acbb86847)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9616e95acbb86847)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9616e95acbb86847)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9616e95acbb86847)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9616e95acbb86847)]
    fn rust_9616e95acbb86847(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9616e95acbb86847"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9616e95acbb86847(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9616E95ACBB86847,
        GROUP_NAME,
        "count_rust_category_category_9616e95acbb86847"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9616e95acbb86847)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9616e95acbb86847)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9616e95acbb86847)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9616e95acbb86847)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9616e95acbb86847)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9616e95acbb86847)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9616e95acbb86847)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9616e95acbb86847)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9616e95acbb86847)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9616e95acbb86847)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9616e95acbb86847)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9616e95acbb86847)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9616e95acbb86847)]
    fn reference_9616e95acbb86847(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9616e95acbb86847"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ab81e54af7559658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_AB81E54AF7559658, GROUP_NAME, "count_pcre_w_ab81e54af7559658")]
    #[bench::empty(args = (0usize), setup = setup_native_ab81e54af7559658)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ab81e54af7559658)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ab81e54af7559658)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ab81e54af7559658)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ab81e54af7559658)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ab81e54af7559658)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ab81e54af7559658)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ab81e54af7559658)]
    #[bench::space_run(args = (8usize), setup = setup_native_ab81e54af7559658)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ab81e54af7559658)]
    #[bench::alternating(args = (10usize), setup = setup_native_ab81e54af7559658)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ab81e54af7559658)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ab81e54af7559658)]
    fn native_ab81e54af7559658(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ab81e54af7559658"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab81e54af7559658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AB81E54AF7559658, GROUP_NAME, "count_rust_w_ab81e54af7559658")]
    #[bench::empty(args = (0usize), setup = setup_rust_ab81e54af7559658)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab81e54af7559658)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab81e54af7559658)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab81e54af7559658)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab81e54af7559658)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab81e54af7559658)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab81e54af7559658)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab81e54af7559658)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab81e54af7559658)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab81e54af7559658)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab81e54af7559658)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab81e54af7559658)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab81e54af7559658)]
    fn rust_ab81e54af7559658(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab81e54af7559658"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab81e54af7559658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB81E54AF7559658,
        GROUP_NAME,
        "count_rust_w_ab81e54af7559658"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab81e54af7559658)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab81e54af7559658)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab81e54af7559658)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab81e54af7559658)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab81e54af7559658)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab81e54af7559658)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab81e54af7559658)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab81e54af7559658)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab81e54af7559658)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab81e54af7559658)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab81e54af7559658)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab81e54af7559658)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab81e54af7559658)]
    fn reference_ab81e54af7559658(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab81e54af7559658"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c79f5e74d8b35329(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C79F5E74D8B35329,
        GROUP_NAME,
        "count_rust_version_c79f5e74d8b35329"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c79f5e74d8b35329)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c79f5e74d8b35329)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c79f5e74d8b35329)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c79f5e74d8b35329)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c79f5e74d8b35329)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c79f5e74d8b35329)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c79f5e74d8b35329)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c79f5e74d8b35329)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c79f5e74d8b35329)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c79f5e74d8b35329)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c79f5e74d8b35329)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c79f5e74d8b35329)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c79f5e74d8b35329)]
    fn rust_c79f5e74d8b35329(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c79f5e74d8b35329"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c79f5e74d8b35329(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C79F5E74D8B35329,
        GROUP_NAME,
        "count_rust_version_c79f5e74d8b35329"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c79f5e74d8b35329)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c79f5e74d8b35329)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c79f5e74d8b35329)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c79f5e74d8b35329)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c79f5e74d8b35329)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c79f5e74d8b35329)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c79f5e74d8b35329)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c79f5e74d8b35329)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c79f5e74d8b35329)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c79f5e74d8b35329)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c79f5e74d8b35329)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c79f5e74d8b35329)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c79f5e74d8b35329)]
    fn reference_c79f5e74d8b35329(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c79f5e74d8b35329"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cacf6bfe3bda28f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CACF6BFE3BDA28F7,
        GROUP_NAME,
        "count_rust_title_title_cacf6bfe3bda28f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cacf6bfe3bda28f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cacf6bfe3bda28f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cacf6bfe3bda28f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cacf6bfe3bda28f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cacf6bfe3bda28f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cacf6bfe3bda28f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cacf6bfe3bda28f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cacf6bfe3bda28f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cacf6bfe3bda28f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cacf6bfe3bda28f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cacf6bfe3bda28f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cacf6bfe3bda28f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cacf6bfe3bda28f7)]
    fn rust_cacf6bfe3bda28f7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cacf6bfe3bda28f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cacf6bfe3bda28f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CACF6BFE3BDA28F7,
        GROUP_NAME,
        "count_rust_title_title_cacf6bfe3bda28f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cacf6bfe3bda28f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cacf6bfe3bda28f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cacf6bfe3bda28f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cacf6bfe3bda28f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cacf6bfe3bda28f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cacf6bfe3bda28f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cacf6bfe3bda28f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cacf6bfe3bda28f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cacf6bfe3bda28f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cacf6bfe3bda28f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cacf6bfe3bda28f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cacf6bfe3bda28f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cacf6bfe3bda28f7)]
    fn reference_cacf6bfe3bda28f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cacf6bfe3bda28f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dce6e2ede47647fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCE6E2EDE47647FE,
        GROUP_NAME,
        "count_rust_type_module_src_dce6e2ede47647fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dce6e2ede47647fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dce6e2ede47647fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dce6e2ede47647fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dce6e2ede47647fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dce6e2ede47647fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dce6e2ede47647fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dce6e2ede47647fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dce6e2ede47647fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dce6e2ede47647fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dce6e2ede47647fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dce6e2ede47647fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dce6e2ede47647fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dce6e2ede47647fe)]
    fn rust_dce6e2ede47647fe(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dce6e2ede47647fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dce6e2ede47647fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCE6E2EDE47647FE,
        GROUP_NAME,
        "count_rust_type_module_src_dce6e2ede47647fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dce6e2ede47647fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dce6e2ede47647fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dce6e2ede47647fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dce6e2ede47647fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dce6e2ede47647fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dce6e2ede47647fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dce6e2ede47647fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dce6e2ede47647fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dce6e2ede47647fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dce6e2ede47647fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dce6e2ede47647fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dce6e2ede47647fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dce6e2ede47647fe)]
    fn reference_dce6e2ede47647fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dce6e2ede47647fe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_611d4abccdfb926f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_611D4ABCCDFB926F,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_611d4abccdfb926f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_611d4abccdfb926f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_611d4abccdfb926f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_611d4abccdfb926f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_611d4abccdfb926f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_611d4abccdfb926f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_611d4abccdfb926f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_611d4abccdfb926f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_611d4abccdfb926f)]
    #[bench::space_run(args = (8usize), setup = setup_native_611d4abccdfb926f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_611d4abccdfb926f)]
    #[bench::alternating(args = (10usize), setup = setup_native_611d4abccdfb926f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_611d4abccdfb926f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_611d4abccdfb926f)]
    fn native_611d4abccdfb926f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_611d4abccdfb926f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_611d4abccdfb926f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_611D4ABCCDFB926F,
        GROUP_NAME,
        "count_rust_a_z0_9_a_611d4abccdfb926f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_611d4abccdfb926f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_611d4abccdfb926f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_611d4abccdfb926f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_611d4abccdfb926f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_611d4abccdfb926f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_611d4abccdfb926f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_611d4abccdfb926f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_611d4abccdfb926f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_611d4abccdfb926f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_611d4abccdfb926f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_611d4abccdfb926f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_611d4abccdfb926f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_611d4abccdfb926f)]
    fn rust_611d4abccdfb926f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_611d4abccdfb926f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_611d4abccdfb926f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_611D4ABCCDFB926F,
        GROUP_NAME,
        "count_rust_a_z0_9_a_611d4abccdfb926f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_611d4abccdfb926f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_611d4abccdfb926f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_611d4abccdfb926f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_611d4abccdfb926f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_611d4abccdfb926f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_611d4abccdfb926f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_611d4abccdfb926f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_611d4abccdfb926f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_611d4abccdfb926f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_611d4abccdfb926f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_611d4abccdfb926f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_611d4abccdfb926f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_611d4abccdfb926f)]
    fn reference_611d4abccdfb926f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_611d4abccdfb926f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ba7744f64fb0a61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BA7744F64FB0A61,
        GROUP_NAME,
        "count_pcre_a_z_s_6ba7744f64fb0a61"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ba7744f64fb0a61)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ba7744f64fb0a61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ba7744f64fb0a61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ba7744f64fb0a61)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ba7744f64fb0a61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ba7744f64fb0a61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ba7744f64fb0a61)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ba7744f64fb0a61)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ba7744f64fb0a61)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ba7744f64fb0a61)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ba7744f64fb0a61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ba7744f64fb0a61)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ba7744f64fb0a61)]
    fn native_6ba7744f64fb0a61(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ba7744f64fb0a61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ba7744f64fb0a61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6BA7744F64FB0A61, GROUP_NAME, "count_rust_a_z_s_6ba7744f64fb0a61")]
    #[bench::empty(args = (0usize), setup = setup_rust_6ba7744f64fb0a61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ba7744f64fb0a61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ba7744f64fb0a61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ba7744f64fb0a61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ba7744f64fb0a61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ba7744f64fb0a61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ba7744f64fb0a61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ba7744f64fb0a61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ba7744f64fb0a61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ba7744f64fb0a61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ba7744f64fb0a61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ba7744f64fb0a61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ba7744f64fb0a61)]
    fn rust_6ba7744f64fb0a61(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ba7744f64fb0a61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ba7744f64fb0a61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BA7744F64FB0A61,
        GROUP_NAME,
        "count_rust_a_z_s_6ba7744f64fb0a61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ba7744f64fb0a61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ba7744f64fb0a61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ba7744f64fb0a61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ba7744f64fb0a61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ba7744f64fb0a61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ba7744f64fb0a61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ba7744f64fb0a61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ba7744f64fb0a61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ba7744f64fb0a61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ba7744f64fb0a61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ba7744f64fb0a61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ba7744f64fb0a61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ba7744f64fb0a61)]
    fn reference_6ba7744f64fb0a61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ba7744f64fb0a61"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af8aa2c11dcbd297(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF8AA2C11DCBD297,
        GROUP_NAME,
        "count_pcre_bytes_0_9_sms_af8aa2c11dcbd297"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af8aa2c11dcbd297)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af8aa2c11dcbd297)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af8aa2c11dcbd297)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af8aa2c11dcbd297)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af8aa2c11dcbd297)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af8aa2c11dcbd297)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af8aa2c11dcbd297)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af8aa2c11dcbd297)]
    #[bench::space_run(args = (8usize), setup = setup_native_af8aa2c11dcbd297)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af8aa2c11dcbd297)]
    #[bench::alternating(args = (10usize), setup = setup_native_af8aa2c11dcbd297)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af8aa2c11dcbd297)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af8aa2c11dcbd297)]
    fn native_af8aa2c11dcbd297(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af8aa2c11dcbd297"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af8aa2c11dcbd297(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF8AA2C11DCBD297,
        GROUP_NAME,
        "count_rust_bytes_0_9_sms_af8aa2c11dcbd297"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af8aa2c11dcbd297)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af8aa2c11dcbd297)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af8aa2c11dcbd297)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af8aa2c11dcbd297)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af8aa2c11dcbd297)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af8aa2c11dcbd297)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af8aa2c11dcbd297)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af8aa2c11dcbd297)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af8aa2c11dcbd297)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af8aa2c11dcbd297)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af8aa2c11dcbd297)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af8aa2c11dcbd297)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af8aa2c11dcbd297)]
    fn rust_af8aa2c11dcbd297(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af8aa2c11dcbd297"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af8aa2c11dcbd297(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF8AA2C11DCBD297,
        GROUP_NAME,
        "count_rust_bytes_0_9_sms_af8aa2c11dcbd297"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af8aa2c11dcbd297)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af8aa2c11dcbd297)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af8aa2c11dcbd297)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af8aa2c11dcbd297)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af8aa2c11dcbd297)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af8aa2c11dcbd297)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af8aa2c11dcbd297)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af8aa2c11dcbd297)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af8aa2c11dcbd297)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af8aa2c11dcbd297)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af8aa2c11dcbd297)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af8aa2c11dcbd297)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af8aa2c11dcbd297)]
    fn reference_af8aa2c11dcbd297(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af8aa2c11dcbd297"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d125a5d35112c7c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D125A5D35112C7C3,
        GROUP_NAME,
        "count_pcre_a_z0_9_d125a5d35112c7c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d125a5d35112c7c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d125a5d35112c7c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d125a5d35112c7c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d125a5d35112c7c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d125a5d35112c7c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d125a5d35112c7c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d125a5d35112c7c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d125a5d35112c7c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_d125a5d35112c7c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d125a5d35112c7c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_d125a5d35112c7c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d125a5d35112c7c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d125a5d35112c7c3)]
    fn native_d125a5d35112c7c3(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d125a5d35112c7c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d125a5d35112c7c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D125A5D35112C7C3,
        GROUP_NAME,
        "count_rust_a_z0_9_d125a5d35112c7c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d125a5d35112c7c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d125a5d35112c7c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d125a5d35112c7c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d125a5d35112c7c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d125a5d35112c7c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d125a5d35112c7c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d125a5d35112c7c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d125a5d35112c7c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d125a5d35112c7c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d125a5d35112c7c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d125a5d35112c7c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d125a5d35112c7c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d125a5d35112c7c3)]
    fn rust_d125a5d35112c7c3(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d125a5d35112c7c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d125a5d35112c7c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D125A5D35112C7C3,
        GROUP_NAME,
        "count_rust_a_z0_9_d125a5d35112c7c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d125a5d35112c7c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d125a5d35112c7c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d125a5d35112c7c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d125a5d35112c7c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d125a5d35112c7c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d125a5d35112c7c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d125a5d35112c7c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d125a5d35112c7c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d125a5d35112c7c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d125a5d35112c7c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d125a5d35112c7c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d125a5d35112c7c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d125a5d35112c7c3)]
    fn reference_d125a5d35112c7c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d125a5d35112c7c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77af9c2b1682f49d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77AF9C2B1682F49D,
        GROUP_NAME,
        "count_pcre_mobile_alcatel_a_za_77af9c2b1682f49d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77af9c2b1682f49d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77af9c2b1682f49d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77af9c2b1682f49d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77af9c2b1682f49d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77af9c2b1682f49d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77af9c2b1682f49d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77af9c2b1682f49d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77af9c2b1682f49d)]
    #[bench::space_run(args = (8usize), setup = setup_native_77af9c2b1682f49d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77af9c2b1682f49d)]
    #[bench::alternating(args = (10usize), setup = setup_native_77af9c2b1682f49d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77af9c2b1682f49d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77af9c2b1682f49d)]
    fn native_77af9c2b1682f49d(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77af9c2b1682f49d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77af9c2b1682f49d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77AF9C2B1682F49D,
        GROUP_NAME,
        "count_rust_mobile_alcatel_a_za_77af9c2b1682f49d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77af9c2b1682f49d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77af9c2b1682f49d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77af9c2b1682f49d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77af9c2b1682f49d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77af9c2b1682f49d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77af9c2b1682f49d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77af9c2b1682f49d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77af9c2b1682f49d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77af9c2b1682f49d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77af9c2b1682f49d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77af9c2b1682f49d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77af9c2b1682f49d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77af9c2b1682f49d)]
    fn rust_77af9c2b1682f49d(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77af9c2b1682f49d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77af9c2b1682f49d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77AF9C2B1682F49D,
        GROUP_NAME,
        "count_rust_mobile_alcatel_a_za_77af9c2b1682f49d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77af9c2b1682f49d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77af9c2b1682f49d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77af9c2b1682f49d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77af9c2b1682f49d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77af9c2b1682f49d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77af9c2b1682f49d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77af9c2b1682f49d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77af9c2b1682f49d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77af9c2b1682f49d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77af9c2b1682f49d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77af9c2b1682f49d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77af9c2b1682f49d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77af9c2b1682f49d)]
    fn reference_77af9c2b1682f49d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77af9c2b1682f49d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7061d400effb6e4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7061D400EFFB6E4F, GROUP_NAME, "count_pcre_d_d_7061d400effb6e4f")]
    #[bench::empty(args = (0usize), setup = setup_native_7061d400effb6e4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7061d400effb6e4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7061d400effb6e4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7061d400effb6e4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7061d400effb6e4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7061d400effb6e4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7061d400effb6e4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7061d400effb6e4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_7061d400effb6e4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7061d400effb6e4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_7061d400effb6e4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7061d400effb6e4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7061d400effb6e4f)]
    fn native_7061d400effb6e4f(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7061d400effb6e4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7061d400effb6e4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7061D400EFFB6E4F, GROUP_NAME, "count_rust_d_d_7061d400effb6e4f")]
    #[bench::empty(args = (0usize), setup = setup_rust_7061d400effb6e4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7061d400effb6e4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7061d400effb6e4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7061d400effb6e4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7061d400effb6e4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7061d400effb6e4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7061d400effb6e4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7061d400effb6e4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7061d400effb6e4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7061d400effb6e4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7061d400effb6e4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7061d400effb6e4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7061d400effb6e4f)]
    fn rust_7061d400effb6e4f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7061d400effb6e4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7061d400effb6e4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7061D400EFFB6E4F,
        GROUP_NAME,
        "count_rust_d_d_7061d400effb6e4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7061d400effb6e4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7061d400effb6e4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7061d400effb6e4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7061d400effb6e4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7061d400effb6e4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7061d400effb6e4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7061d400effb6e4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7061d400effb6e4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7061d400effb6e4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7061d400effb6e4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7061d400effb6e4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7061d400effb6e4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7061d400effb6e4f)]
    fn reference_7061d400effb6e4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7061d400effb6e4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10607ec8bce25397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10607EC8BCE25397,
        GROUP_NAME,
        "count_pcre_wp_image_d_10607ec8bce25397"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10607ec8bce25397)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10607ec8bce25397)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10607ec8bce25397)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10607ec8bce25397)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10607ec8bce25397)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10607ec8bce25397)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10607ec8bce25397)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10607ec8bce25397)]
    #[bench::space_run(args = (8usize), setup = setup_native_10607ec8bce25397)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10607ec8bce25397)]
    #[bench::alternating(args = (10usize), setup = setup_native_10607ec8bce25397)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10607ec8bce25397)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10607ec8bce25397)]
    fn native_10607ec8bce25397(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10607ec8bce25397"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10607ec8bce25397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10607EC8BCE25397,
        GROUP_NAME,
        "count_rust_wp_image_d_10607ec8bce25397"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10607ec8bce25397)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10607ec8bce25397)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10607ec8bce25397)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10607ec8bce25397)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10607ec8bce25397)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10607ec8bce25397)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10607ec8bce25397)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10607ec8bce25397)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10607ec8bce25397)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10607ec8bce25397)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10607ec8bce25397)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10607ec8bce25397)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10607ec8bce25397)]
    fn rust_10607ec8bce25397(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10607ec8bce25397"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10607ec8bce25397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10607EC8BCE25397,
        GROUP_NAME,
        "count_rust_wp_image_d_10607ec8bce25397"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10607ec8bce25397)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10607ec8bce25397)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10607ec8bce25397)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10607ec8bce25397)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10607ec8bce25397)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10607ec8bce25397)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10607ec8bce25397)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10607ec8bce25397)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10607ec8bce25397)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10607ec8bce25397)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10607ec8bce25397)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10607ec8bce25397)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10607ec8bce25397)]
    fn reference_10607ec8bce25397(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10607ec8bce25397"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1213bb0ce5cd8091(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1213BB0CE5CD8091,
        GROUP_NAME,
        "count_rust_suffix_1213bb0ce5cd8091"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1213bb0ce5cd8091)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1213bb0ce5cd8091)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1213bb0ce5cd8091)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1213bb0ce5cd8091)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1213bb0ce5cd8091)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1213bb0ce5cd8091)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1213bb0ce5cd8091)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1213bb0ce5cd8091)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1213bb0ce5cd8091)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1213bb0ce5cd8091)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1213bb0ce5cd8091)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1213bb0ce5cd8091)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1213bb0ce5cd8091)]
    fn rust_1213bb0ce5cd8091(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1213bb0ce5cd8091"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1213bb0ce5cd8091(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1213BB0CE5CD8091,
        GROUP_NAME,
        "count_rust_suffix_1213bb0ce5cd8091"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1213bb0ce5cd8091)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1213bb0ce5cd8091)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1213bb0ce5cd8091)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1213bb0ce5cd8091)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1213bb0ce5cd8091)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1213bb0ce5cd8091)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1213bb0ce5cd8091)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1213bb0ce5cd8091)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1213bb0ce5cd8091)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1213bb0ce5cd8091)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1213bb0ce5cd8091)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1213bb0ce5cd8091)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1213bb0ce5cd8091)]
    fn reference_1213bb0ce5cd8091(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1213bb0ce5cd8091"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_184eef06120089e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_184EEF06120089E1,
        GROUP_NAME,
        "count_rust_symbol_184eef06120089e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_184eef06120089e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_184eef06120089e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_184eef06120089e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_184eef06120089e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_184eef06120089e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_184eef06120089e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_184eef06120089e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_184eef06120089e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_184eef06120089e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_184eef06120089e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_184eef06120089e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_184eef06120089e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_184eef06120089e1)]
    fn rust_184eef06120089e1(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_184eef06120089e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_184eef06120089e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_184EEF06120089E1,
        GROUP_NAME,
        "count_rust_symbol_184eef06120089e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_184eef06120089e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_184eef06120089e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_184eef06120089e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_184eef06120089e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_184eef06120089e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_184eef06120089e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_184eef06120089e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_184eef06120089e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_184eef06120089e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_184eef06120089e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_184eef06120089e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_184eef06120089e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_184eef06120089e1)]
    fn reference_184eef06120089e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_184eef06120089e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1eee5c160f0429b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1EEE5C160F0429B1,
        GROUP_NAME,
        "count_pcre_content_length_d_1eee5c160f0429b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1eee5c160f0429b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1eee5c160f0429b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1eee5c160f0429b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1eee5c160f0429b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1eee5c160f0429b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1eee5c160f0429b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1eee5c160f0429b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1eee5c160f0429b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_1eee5c160f0429b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1eee5c160f0429b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_1eee5c160f0429b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1eee5c160f0429b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1eee5c160f0429b1)]
    fn native_1eee5c160f0429b1(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1eee5c160f0429b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1eee5c160f0429b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1EEE5C160F0429B1,
        GROUP_NAME,
        "count_rust_content_length_d_1eee5c160f0429b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1eee5c160f0429b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1eee5c160f0429b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1eee5c160f0429b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1eee5c160f0429b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1eee5c160f0429b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1eee5c160f0429b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1eee5c160f0429b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1eee5c160f0429b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1eee5c160f0429b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1eee5c160f0429b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1eee5c160f0429b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1eee5c160f0429b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1eee5c160f0429b1)]
    fn rust_1eee5c160f0429b1(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1eee5c160f0429b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1eee5c160f0429b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EEE5C160F0429B1,
        GROUP_NAME,
        "count_rust_content_length_d_1eee5c160f0429b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1eee5c160f0429b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1eee5c160f0429b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1eee5c160f0429b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1eee5c160f0429b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1eee5c160f0429b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1eee5c160f0429b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1eee5c160f0429b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1eee5c160f0429b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1eee5c160f0429b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1eee5c160f0429b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1eee5c160f0429b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1eee5c160f0429b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1eee5c160f0429b1)]
    fn reference_1eee5c160f0429b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1eee5c160f0429b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20a78c2f8f09fd91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20A78C2F8F09FD91,
        GROUP_NAME,
        "count_pcre_deferrable_initially_w_20a78c2f8f09fd91"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20a78c2f8f09fd91)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20a78c2f8f09fd91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20a78c2f8f09fd91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20a78c2f8f09fd91)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20a78c2f8f09fd91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20a78c2f8f09fd91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20a78c2f8f09fd91)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20a78c2f8f09fd91)]
    #[bench::space_run(args = (8usize), setup = setup_native_20a78c2f8f09fd91)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20a78c2f8f09fd91)]
    #[bench::alternating(args = (10usize), setup = setup_native_20a78c2f8f09fd91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20a78c2f8f09fd91)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20a78c2f8f09fd91)]
    fn native_20a78c2f8f09fd91(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20a78c2f8f09fd91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20a78c2f8f09fd91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20A78C2F8F09FD91,
        GROUP_NAME,
        "count_rust_deferrable_initially_w_20a78c2f8f09fd91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20a78c2f8f09fd91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20a78c2f8f09fd91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20a78c2f8f09fd91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20a78c2f8f09fd91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20a78c2f8f09fd91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20a78c2f8f09fd91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20a78c2f8f09fd91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20a78c2f8f09fd91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20a78c2f8f09fd91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20a78c2f8f09fd91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20a78c2f8f09fd91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20a78c2f8f09fd91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20a78c2f8f09fd91)]
    fn rust_20a78c2f8f09fd91(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20a78c2f8f09fd91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20a78c2f8f09fd91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20A78C2F8F09FD91,
        GROUP_NAME,
        "count_rust_deferrable_initially_w_20a78c2f8f09fd91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20a78c2f8f09fd91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20a78c2f8f09fd91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20a78c2f8f09fd91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20a78c2f8f09fd91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20a78c2f8f09fd91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20a78c2f8f09fd91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20a78c2f8f09fd91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20a78c2f8f09fd91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20a78c2f8f09fd91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20a78c2f8f09fd91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20a78c2f8f09fd91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20a78c2f8f09fd91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20a78c2f8f09fd91)]
    fn reference_20a78c2f8f09fd91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20a78c2f8f09fd91"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3112c9e2ed754471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3112C9E2ED754471,
        GROUP_NAME,
        "count_pcre_database_d_3112c9e2ed754471"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3112c9e2ed754471)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3112c9e2ed754471)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3112c9e2ed754471)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3112c9e2ed754471)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3112c9e2ed754471)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3112c9e2ed754471)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3112c9e2ed754471)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3112c9e2ed754471)]
    #[bench::space_run(args = (8usize), setup = setup_native_3112c9e2ed754471)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3112c9e2ed754471)]
    #[bench::alternating(args = (10usize), setup = setup_native_3112c9e2ed754471)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3112c9e2ed754471)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3112c9e2ed754471)]
    fn native_3112c9e2ed754471(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3112c9e2ed754471"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3112c9e2ed754471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3112C9E2ED754471,
        GROUP_NAME,
        "count_rust_database_d_3112c9e2ed754471"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3112c9e2ed754471)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3112c9e2ed754471)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3112c9e2ed754471)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3112c9e2ed754471)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3112c9e2ed754471)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3112c9e2ed754471)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3112c9e2ed754471)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3112c9e2ed754471)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3112c9e2ed754471)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3112c9e2ed754471)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3112c9e2ed754471)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3112c9e2ed754471)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3112c9e2ed754471)]
    fn rust_3112c9e2ed754471(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3112c9e2ed754471"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3112c9e2ed754471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3112C9E2ED754471,
        GROUP_NAME,
        "count_rust_database_d_3112c9e2ed754471"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3112c9e2ed754471)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3112c9e2ed754471)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3112c9e2ed754471)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3112c9e2ed754471)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3112c9e2ed754471)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3112c9e2ed754471)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3112c9e2ed754471)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3112c9e2ed754471)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3112c9e2ed754471)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3112c9e2ed754471)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3112c9e2ed754471)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3112c9e2ed754471)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3112c9e2ed754471)]
    fn reference_3112c9e2ed754471(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3112c9e2ed754471"
        );
        std::hint::black_box(result)
    }
    fn setup_native_312a4344074fb651(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_312A4344074FB651,
        GROUP_NAME,
        "count_pcre_gnu_wget_1_d_312a4344074fb651"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_312a4344074fb651)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_312a4344074fb651)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_312a4344074fb651)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_312a4344074fb651)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_312a4344074fb651)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_312a4344074fb651)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_312a4344074fb651)]
    #[bench::zero_run(args = (7usize), setup = setup_native_312a4344074fb651)]
    #[bench::space_run(args = (8usize), setup = setup_native_312a4344074fb651)]
    #[bench::newline_run(args = (9usize), setup = setup_native_312a4344074fb651)]
    #[bench::alternating(args = (10usize), setup = setup_native_312a4344074fb651)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_312a4344074fb651)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_312a4344074fb651)]
    fn native_312a4344074fb651(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_312a4344074fb651"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_312a4344074fb651(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_312A4344074FB651,
        GROUP_NAME,
        "count_rust_gnu_wget_1_d_312a4344074fb651"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_312a4344074fb651)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_312a4344074fb651)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_312a4344074fb651)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_312a4344074fb651)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_312a4344074fb651)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_312a4344074fb651)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_312a4344074fb651)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_312a4344074fb651)]
    #[bench::space_run(args = (8usize), setup = setup_rust_312a4344074fb651)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_312a4344074fb651)]
    #[bench::alternating(args = (10usize), setup = setup_rust_312a4344074fb651)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_312a4344074fb651)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_312a4344074fb651)]
    fn rust_312a4344074fb651(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_312a4344074fb651"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_312a4344074fb651(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_312A4344074FB651,
        GROUP_NAME,
        "count_rust_gnu_wget_1_d_312a4344074fb651"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_312a4344074fb651)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_312a4344074fb651)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_312a4344074fb651)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_312a4344074fb651)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_312a4344074fb651)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_312a4344074fb651)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_312a4344074fb651)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_312a4344074fb651)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_312a4344074fb651)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_312a4344074fb651)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_312a4344074fb651)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_312a4344074fb651)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_312a4344074fb651)]
    fn reference_312a4344074fb651(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_312a4344074fb651"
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
                criterion::BenchmarkId::new(RUST_02453122F6FF2D4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02453122f6ff2d4d(regime);
                    bencher.iter(|| rust_02453122f6ff2d4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02453122F6FF2D4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02453122f6ff2d4d(regime);
                    bencher.iter(|| reference_02453122f6ff2d4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_249F1FE025D60117.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_249f1fe025d60117(regime);
                    bencher.iter(|| rust_249f1fe025d60117(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_249F1FE025D60117.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_249f1fe025d60117(regime);
                    bencher.iter(|| reference_249f1fe025d60117(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67601983B3297AB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67601983b3297ab4(regime);
                    bencher.iter(|| rust_67601983b3297ab4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67601983B3297AB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67601983b3297ab4(regime);
                    bencher.iter(|| reference_67601983b3297ab4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEBA995554D39F80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aeba995554d39f80(regime);
                    bencher.iter(|| rust_aeba995554d39f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEBA995554D39F80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aeba995554d39f80(regime);
                    bencher.iter(|| reference_aeba995554d39f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B57AA57ACD065F1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b57aa57acd065f1a(regime);
                    bencher.iter(|| native_b57aa57acd065f1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B57AA57ACD065F1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b57aa57acd065f1a(regime);
                    bencher.iter(|| rust_b57aa57acd065f1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B57AA57ACD065F1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b57aa57acd065f1a(regime);
                    bencher.iter(|| reference_b57aa57acd065f1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_13386D491581352D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_13386d491581352d(regime);
                    bencher.iter(|| rust_13386d491581352d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13386D491581352D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13386d491581352d(regime);
                    bencher.iter(|| reference_13386d491581352d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_131B19D13945B323.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_131b19d13945b323(regime);
                    bencher.iter(|| native_131b19d13945b323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_131B19D13945B323.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_131b19d13945b323(regime);
                    bencher.iter(|| rust_131b19d13945b323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_131B19D13945B323.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_131b19d13945b323(regime);
                    bencher.iter(|| reference_131b19d13945b323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28A0798FF56E9DD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28a0798ff56e9dd6(regime);
                    bencher.iter(|| rust_28a0798ff56e9dd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28A0798FF56E9DD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28a0798ff56e9dd6(regime);
                    bencher.iter(|| reference_28a0798ff56e9dd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34D1E51EBE97A3A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34d1e51ebe97a3a3(regime);
                    bencher.iter(|| native_34d1e51ebe97a3a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34D1E51EBE97A3A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34d1e51ebe97a3a3(regime);
                    bencher.iter(|| rust_34d1e51ebe97a3a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34D1E51EBE97A3A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34d1e51ebe97a3a3(regime);
                    bencher.iter(|| reference_34d1e51ebe97a3a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33474760A20242CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33474760a20242cf(regime);
                    bencher.iter(|| rust_33474760a20242cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33474760A20242CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33474760a20242cf(regime);
                    bencher.iter(|| reference_33474760a20242cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61289AE75E8FA308.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61289ae75e8fa308(regime);
                    bencher.iter(|| rust_61289ae75e8fa308(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61289AE75E8FA308.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61289ae75e8fa308(regime);
                    bencher.iter(|| reference_61289ae75e8fa308(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_01C2F2BA5D20696A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_01c2f2ba5d20696a(regime);
                    bencher.iter(|| rust_01c2f2ba5d20696a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01C2F2BA5D20696A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01c2f2ba5d20696a(regime);
                    bencher.iter(|| reference_01c2f2ba5d20696a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DF46512004DD053.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6df46512004dd053(regime);
                    bencher.iter(|| rust_6df46512004dd053(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DF46512004DD053.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6df46512004dd053(regime);
                    bencher.iter(|| reference_6df46512004dd053(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9130FEFD4F5144A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9130fefd4f5144a0(regime);
                    bencher.iter(|| rust_9130fefd4f5144a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9130FEFD4F5144A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9130fefd4f5144a0(regime);
                    bencher.iter(|| reference_9130fefd4f5144a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9616E95ACBB86847.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9616e95acbb86847(regime);
                    bencher.iter(|| rust_9616e95acbb86847(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9616E95ACBB86847.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9616e95acbb86847(regime);
                    bencher.iter(|| reference_9616e95acbb86847(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AB81E54AF7559658.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ab81e54af7559658(regime);
                    bencher.iter(|| native_ab81e54af7559658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB81E54AF7559658.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab81e54af7559658(regime);
                    bencher.iter(|| rust_ab81e54af7559658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB81E54AF7559658.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab81e54af7559658(regime);
                    bencher.iter(|| reference_ab81e54af7559658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C79F5E74D8B35329.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c79f5e74d8b35329(regime);
                    bencher.iter(|| rust_c79f5e74d8b35329(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C79F5E74D8B35329.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c79f5e74d8b35329(regime);
                    bencher.iter(|| reference_c79f5e74d8b35329(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CACF6BFE3BDA28F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cacf6bfe3bda28f7(regime);
                    bencher.iter(|| rust_cacf6bfe3bda28f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CACF6BFE3BDA28F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cacf6bfe3bda28f7(regime);
                    bencher.iter(|| reference_cacf6bfe3bda28f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCE6E2EDE47647FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dce6e2ede47647fe(regime);
                    bencher.iter(|| rust_dce6e2ede47647fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCE6E2EDE47647FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dce6e2ede47647fe(regime);
                    bencher.iter(|| reference_dce6e2ede47647fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_611D4ABCCDFB926F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_611d4abccdfb926f(regime);
                    bencher.iter(|| native_611d4abccdfb926f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_611D4ABCCDFB926F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_611d4abccdfb926f(regime);
                    bencher.iter(|| rust_611d4abccdfb926f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_611D4ABCCDFB926F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_611d4abccdfb926f(regime);
                    bencher.iter(|| reference_611d4abccdfb926f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BA7744F64FB0A61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ba7744f64fb0a61(regime);
                    bencher.iter(|| native_6ba7744f64fb0a61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BA7744F64FB0A61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ba7744f64fb0a61(regime);
                    bencher.iter(|| rust_6ba7744f64fb0a61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BA7744F64FB0A61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ba7744f64fb0a61(regime);
                    bencher.iter(|| reference_6ba7744f64fb0a61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF8AA2C11DCBD297.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af8aa2c11dcbd297(regime);
                    bencher.iter(|| native_af8aa2c11dcbd297(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF8AA2C11DCBD297.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af8aa2c11dcbd297(regime);
                    bencher.iter(|| rust_af8aa2c11dcbd297(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF8AA2C11DCBD297.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af8aa2c11dcbd297(regime);
                    bencher.iter(|| reference_af8aa2c11dcbd297(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D125A5D35112C7C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d125a5d35112c7c3(regime);
                    bencher.iter(|| native_d125a5d35112c7c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D125A5D35112C7C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d125a5d35112c7c3(regime);
                    bencher.iter(|| rust_d125a5d35112c7c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D125A5D35112C7C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d125a5d35112c7c3(regime);
                    bencher.iter(|| reference_d125a5d35112c7c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77AF9C2B1682F49D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77af9c2b1682f49d(regime);
                    bencher.iter(|| native_77af9c2b1682f49d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77AF9C2B1682F49D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77af9c2b1682f49d(regime);
                    bencher.iter(|| rust_77af9c2b1682f49d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77AF9C2B1682F49D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77af9c2b1682f49d(regime);
                    bencher.iter(|| reference_77af9c2b1682f49d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7061D400EFFB6E4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7061d400effb6e4f(regime);
                    bencher.iter(|| native_7061d400effb6e4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7061D400EFFB6E4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7061d400effb6e4f(regime);
                    bencher.iter(|| rust_7061d400effb6e4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7061D400EFFB6E4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7061d400effb6e4f(regime);
                    bencher.iter(|| reference_7061d400effb6e4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10607EC8BCE25397.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10607ec8bce25397(regime);
                    bencher.iter(|| native_10607ec8bce25397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10607EC8BCE25397.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10607ec8bce25397(regime);
                    bencher.iter(|| rust_10607ec8bce25397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10607EC8BCE25397.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10607ec8bce25397(regime);
                    bencher.iter(|| reference_10607ec8bce25397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1213BB0CE5CD8091.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1213bb0ce5cd8091(regime);
                    bencher.iter(|| rust_1213bb0ce5cd8091(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1213BB0CE5CD8091.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1213bb0ce5cd8091(regime);
                    bencher.iter(|| reference_1213bb0ce5cd8091(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_184EEF06120089E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_184eef06120089e1(regime);
                    bencher.iter(|| rust_184eef06120089e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_184EEF06120089E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_184eef06120089e1(regime);
                    bencher.iter(|| reference_184eef06120089e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1EEE5C160F0429B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1eee5c160f0429b1(regime);
                    bencher.iter(|| native_1eee5c160f0429b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EEE5C160F0429B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1eee5c160f0429b1(regime);
                    bencher.iter(|| rust_1eee5c160f0429b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EEE5C160F0429B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1eee5c160f0429b1(regime);
                    bencher.iter(|| reference_1eee5c160f0429b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20A78C2F8F09FD91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20a78c2f8f09fd91(regime);
                    bencher.iter(|| native_20a78c2f8f09fd91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20A78C2F8F09FD91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20a78c2f8f09fd91(regime);
                    bencher.iter(|| rust_20a78c2f8f09fd91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20A78C2F8F09FD91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20a78c2f8f09fd91(regime);
                    bencher.iter(|| reference_20a78c2f8f09fd91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3112C9E2ED754471.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3112c9e2ed754471(regime);
                    bencher.iter(|| native_3112c9e2ed754471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3112C9E2ED754471.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3112c9e2ed754471(regime);
                    bencher.iter(|| rust_3112c9e2ed754471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3112C9E2ED754471.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3112c9e2ed754471(regime);
                    bencher.iter(|| reference_3112c9e2ed754471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_312A4344074FB651.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_312a4344074fb651(regime);
                    bencher.iter(|| native_312a4344074fb651(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_312A4344074FB651.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_312a4344074fb651(regime);
                    bencher.iter(|| rust_312a4344074fb651(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_312A4344074FB651.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_312a4344074fb651(regime);
                    bencher.iter(|| reference_312a4344074fb651(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_02453122F6FF2D4D , REFERENCE_02453122F6FF2D4D , RUST_249F1FE025D60117 , REFERENCE_249F1FE025D60117 , RUST_67601983B3297AB4 , REFERENCE_67601983B3297AB4 , RUST_AEBA995554D39F80 , REFERENCE_AEBA995554D39F80 , NATIVE_B57AA57ACD065F1A , RUST_B57AA57ACD065F1A , REFERENCE_B57AA57ACD065F1A , RUST_13386D491581352D , REFERENCE_13386D491581352D , NATIVE_131B19D13945B323 , RUST_131B19D13945B323 , REFERENCE_131B19D13945B323 , RUST_28A0798FF56E9DD6 , REFERENCE_28A0798FF56E9DD6 , NATIVE_34D1E51EBE97A3A3 , RUST_34D1E51EBE97A3A3 , REFERENCE_34D1E51EBE97A3A3 , RUST_33474760A20242CF , REFERENCE_33474760A20242CF , RUST_61289AE75E8FA308 , REFERENCE_61289AE75E8FA308 , RUST_01C2F2BA5D20696A , REFERENCE_01C2F2BA5D20696A , RUST_6DF46512004DD053 , REFERENCE_6DF46512004DD053 , RUST_9130FEFD4F5144A0 , REFERENCE_9130FEFD4F5144A0 , RUST_9616E95ACBB86847 , REFERENCE_9616E95ACBB86847 , NATIVE_AB81E54AF7559658 , RUST_AB81E54AF7559658 , REFERENCE_AB81E54AF7559658 , RUST_C79F5E74D8B35329 , REFERENCE_C79F5E74D8B35329 , RUST_CACF6BFE3BDA28F7 , REFERENCE_CACF6BFE3BDA28F7 , RUST_DCE6E2EDE47647FE , REFERENCE_DCE6E2EDE47647FE , NATIVE_611D4ABCCDFB926F , RUST_611D4ABCCDFB926F , REFERENCE_611D4ABCCDFB926F , NATIVE_6BA7744F64FB0A61 , RUST_6BA7744F64FB0A61 , REFERENCE_6BA7744F64FB0A61 , NATIVE_AF8AA2C11DCBD297 , RUST_AF8AA2C11DCBD297 , REFERENCE_AF8AA2C11DCBD297 , NATIVE_D125A5D35112C7C3 , RUST_D125A5D35112C7C3 , REFERENCE_D125A5D35112C7C3 , NATIVE_77AF9C2B1682F49D , RUST_77AF9C2B1682F49D , REFERENCE_77AF9C2B1682F49D , NATIVE_7061D400EFFB6E4F , RUST_7061D400EFFB6E4F , REFERENCE_7061D400EFFB6E4F , NATIVE_10607EC8BCE25397 , RUST_10607EC8BCE25397 , REFERENCE_10607EC8BCE25397 , RUST_1213BB0CE5CD8091 , REFERENCE_1213BB0CE5CD8091 , RUST_184EEF06120089E1 , REFERENCE_184EEF06120089E1 , NATIVE_1EEE5C160F0429B1 , RUST_1EEE5C160F0429B1 , REFERENCE_1EEE5C160F0429B1 , NATIVE_20A78C2F8F09FD91 , RUST_20A78C2F8F09FD91 , REFERENCE_20A78C2F8F09FD91 , NATIVE_3112C9E2ED754471 , RUST_3112C9E2ED754471 , REFERENCE_3112C9E2ED754471 , NATIVE_312A4344074FB651 , RUST_312A4344074FB651 , REFERENCE_312A4344074FB651] , } , } ,);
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
