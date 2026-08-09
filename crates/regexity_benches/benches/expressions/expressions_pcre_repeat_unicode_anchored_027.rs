//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_027";
regexity::regex!(Native0, "/([^/]+)RouteResponse$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "/([^/]+)RouteResponse$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "/([^/]+)DetailResponse$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "/([^/]+)DetailResponse$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, " ([^:\\']+) \\z ", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, " ([^:\\']+) \\z ", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "Controller\\\\(\\w+)Controller::?(\\w+)$",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "Controller\\\\(\\w+)Controller::?(\\w+)$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "uploadedfile:(\\d*)$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "uploadedfile:(\\d*)$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "Template Name:(.*)$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "Template Name:(.*)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "<!--(.*)--\\>", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "<!--(.*)--\\>", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "IEX $[a-zA-Z]{1,8}.downloadstring\\([\"']http",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "IEX $[a-zA-Z]{1,8}.downloadstring\\([\"']http",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, " \\A \\$ ( \\d+ ) ", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, " \\A \\$ ( \\d+ ) ", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, " \\A \\$ ( \\d+ ) \\z ", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, " \\A \\$ ( \\d+ ) \\z ", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, " \\A [{] ( .*? ) [}] ", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, " \\A [{] ( .*? ) [}] ", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, " \\A ( .* ::) \\w+ \\z ", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, " \\A ( .* ::) \\w+ \\z ", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, " \\A ( [-+]? \\d+ ) ( \\d{3} ) ", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, " \\A ( [-+]? \\d+ ) ( \\d{3} ) ", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, " \\A ( . ) [{] ( .+ ) [}] \\z ", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, " \\A ( . ) [{] ( .+ ) [}] \\z ", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, " \\A ([\\w:]*) :: ", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, " \\A ([\\w:]*) :: ", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, " \\A [#] .+ [#] \\z", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, " \\A [#] .+ [#] \\z", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, " \\A [[:upper:]_\\d]+ \\z ", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, " \\A [[:upper:]_\\d]+ \\z ", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, " \\A [\\w:]+ \\z ", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, " \\A [\\w:]+ \\z ", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, " \\A \\@ \\S+ ::EXPORT \\z ", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, " \\A \\@ \\S+ ::EXPORT \\z ", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, " \\A \\$ \\S+ ::VERSION \\z ", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, " \\A \\$ \\S+ ::VERSION \\z ", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, " \\A [[:lower:]_\\d]+ \\z ", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, " \\A [[:lower:]_\\d]+ \\z ", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, " \\A v \\d+ \\z ", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, " \\A v \\d+ \\z ", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, " \\A \\@ \\w+ \\b ", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, " \\A \\@ \\w+ \\b ", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, " \\A [^\\n]* \\n ", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, " \\A [^\\n]* \\n ", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, " \\A qx \\s* ' ", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, " \\A qx \\s* ' ", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, " ^ \\#\\! .* perl ", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, " ^ \\#\\! .* perl ", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, " \\A [#]!.*perl ", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, " \\A [#]!.*perl ", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, " \\A [\\s\\w]* \\z ", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, " \\A [\\s\\w]* \\z ", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, " \\A \\w* \\s* . ", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, " \\A \\w* \\s* . ", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, " \\A _* [[:lower:]\\d]   ", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, " \\A _* [[:lower:]\\d]   ", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, " \\A _* [[:upper:]\\d]   ", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, " \\A _* [[:upper:]\\d]   ", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, " \\A [-+]? [1-9] [\\d_]* \\z ", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, " \\A [-+]? [1-9] [\\d_]* \\z ", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3576usize,
        id: "a3f1337a04c5b91d",
        pattern: "/([^/]+)RouteResponse$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/Api/ApiDefinition/Generator/StoreApiGenerator.php",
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
        index: 3574usize,
        id: "ea8a04d22a0b2797",
        pattern: "/([^/]+)DetailResponse$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/Api/ApiDefinition/Generator/StoreApiGenerator.php",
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
        index: 127usize,
        id: "6e3ee7dcb4905644",
        pattern: " ([^:\\']+) \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Document.pm",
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
        index: 4782usize,
        id: "94fe2ebd7968730c",
        pattern: "Controller\\\\(\\w+)Controller::?(\\w+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Storefront/Framework/Twig/TemplateDataExtension.php",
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
        index: 13845usize,
        id: "1e2e2a4dd1a35ffc",
        pattern: "uploadedfile:(\\d*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/script/import_scripts/yammer.rb",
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
        index: 5192usize,
        id: "a0ef78a7c3f5e135",
        pattern: "Template Name:(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/file.php",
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
        index: 4202usize,
        id: "e04cd90c926f7ea3",
        pattern: "<!--(.*)--\\>",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Email.php",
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
        index: 4900usize,
        id: "d96abd80b244e056",
        pattern: "IEX $[a-zA-Z]{1,8}.downloadstring\\([\"']http",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_powershell_susp.yar",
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
        index: 195usize,
        id: "98de19db21afdcaa",
        pattern: " \\A \\$ ( \\d+ ) ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitUnusedCapture.pm",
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
        index: 196usize,
        id: "4a65ebf039032ad8",
        pattern: " \\A \\$ ( \\d+ ) \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitUnusedCapture.pm",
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
        index: 193usize,
        id: "fb6e392f3155ea8c",
        pattern: " \\A [{] ( .*? ) [}] ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitUnusedCapture.pm",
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
        index: 174usize,
        id: "da30f26a52a7e86b",
        pattern: " \\A ( .* ::) \\w+ \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Subroutines/RequireArgUnpacking.pm",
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
        index: 176usize,
        id: "6f917196eb05a86f",
        pattern: " \\A ( [-+]? \\d+ ) ( \\d{3} ) ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Command.pm",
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
        index: 173usize,
        id: "362f20bf57ac3c55",
        pattern: " \\A ( . ) [{] ( .+ ) [}] \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Variables/ProhibitPunctuationVars.pm",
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
        index: 179usize,
        id: "8ed062da99646404",
        pattern: " \\A ([\\w:]*) :: ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/ValuesAndExpressions/ProhibitComplexVersion.pm",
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
        index: 182usize,
        id: "60a000f3ccf268b9",
        pattern: " \\A [#] .+ [#] \\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Utils.pm",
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
        index: 188usize,
        id: "41be4e3903922854",
        pattern: " \\A [[:upper:]_\\d]+ \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/NamingConventions/Capitalization.pm",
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
        index: 191usize,
        id: "546dead507681b48",
        pattern: " \\A [\\w:]+ \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitCaptureWithoutTest.pm",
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
        index: 199usize,
        id: "54b99414d51aa5d2",
        pattern: " \\A \\@ \\S+ ::EXPORT \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Modules/ProhibitAutomaticExportation.pm",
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
        index: 197usize,
        id: "a3b7417cb72853c0",
        pattern: " \\A \\$ \\S+ ::VERSION \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Modules/RequireVersionVar.pm",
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
        index: 187usize,
        id: "e9d4420b77a070ab",
        pattern: " \\A [[:lower:]_\\d]+ \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/NamingConventions/Capitalization.pm",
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
        index: 206usize,
        id: "ef1d02c0cbbe5939",
        pattern: " \\A v \\d+ \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/ValuesAndExpressions/RequireConstantVersion.pm",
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
        index: 200usize,
        id: "255cb16bfd9764c4",
        pattern: " \\A \\@ \\w+ \\b ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/ValuesAndExpressions/RequireInterpolationOfMetachars.pm",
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
        index: 192usize,
        id: "16086248fdac209e",
        pattern: " \\A [^\\n]* \\n ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Utils/POD.pm",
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
        index: 205usize,
        id: "16357a720bac8417",
        pattern: " \\A qx \\s* ' ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitUnusedCapture.pm",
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
        index: 216usize,
        id: "20167ec236d16752",
        pattern: " ^ \\#\\! .* perl ",
        engine: "Perl Regexp",
        url: "https://github.com/tokuhirom/Minilla/blob/422453438178b3cbbd5a8b9146e586ad6c2e74c5/lib/Module/BumpVersion.pm",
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
        index: 183usize,
        id: "e5e220a33cb6537b",
        pattern: " \\A [#]!.*perl ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Utils.pm",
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
        index: 190usize,
        id: "426788fcb4faff58",
        pattern: " \\A [\\s\\w]* \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/RequireExtendedFormatting.pm",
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
        index: 201usize,
        id: "426d51b9053fd76e",
        pattern: " \\A \\w* \\s* . ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Variables/ProhibitPunctuationVars.pm",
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
        index: 202usize,
        id: "5d0116c46fc9a082",
        pattern: " \\A _* [[:lower:]\\d]   ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/NamingConventions/Capitalization.pm",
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
        index: 203usize,
        id: "75e9a1293d539ddb",
        pattern: " \\A _* [[:upper:]\\d]   ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/NamingConventions/Capitalization.pm",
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
        index: 186usize,
        id: "e675940406205553",
        pattern: " \\A [-+]? [1-9] [\\d_]* \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/PolicyParameter/Behavior/Integer.pm",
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
    fn setup_native_a3f1337a04c5b91d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3F1337A04C5B91D,
        GROUP_NAME,
        "count_pcre_routeresponse_a3f1337a04c5b91d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3f1337a04c5b91d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3f1337a04c5b91d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3f1337a04c5b91d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3f1337a04c5b91d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3f1337a04c5b91d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3f1337a04c5b91d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3f1337a04c5b91d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3f1337a04c5b91d)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3f1337a04c5b91d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3f1337a04c5b91d)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3f1337a04c5b91d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3f1337a04c5b91d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3f1337a04c5b91d)]
    fn native_a3f1337a04c5b91d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3f1337a04c5b91d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3f1337a04c5b91d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3F1337A04C5B91D,
        GROUP_NAME,
        "count_rust_routeresponse_a3f1337a04c5b91d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3f1337a04c5b91d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3f1337a04c5b91d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3f1337a04c5b91d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3f1337a04c5b91d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3f1337a04c5b91d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3f1337a04c5b91d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3f1337a04c5b91d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3f1337a04c5b91d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3f1337a04c5b91d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3f1337a04c5b91d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3f1337a04c5b91d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3f1337a04c5b91d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3f1337a04c5b91d)]
    fn rust_a3f1337a04c5b91d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3f1337a04c5b91d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3f1337a04c5b91d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3F1337A04C5B91D,
        GROUP_NAME,
        "count_rust_routeresponse_a3f1337a04c5b91d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3f1337a04c5b91d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3f1337a04c5b91d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3f1337a04c5b91d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3f1337a04c5b91d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3f1337a04c5b91d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3f1337a04c5b91d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3f1337a04c5b91d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3f1337a04c5b91d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3f1337a04c5b91d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3f1337a04c5b91d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3f1337a04c5b91d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3f1337a04c5b91d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3f1337a04c5b91d)]
    fn reference_a3f1337a04c5b91d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3f1337a04c5b91d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea8a04d22a0b2797(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA8A04D22A0B2797,
        GROUP_NAME,
        "count_pcre_detailresponse_ea8a04d22a0b2797"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea8a04d22a0b2797)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea8a04d22a0b2797)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea8a04d22a0b2797)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea8a04d22a0b2797)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea8a04d22a0b2797)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea8a04d22a0b2797)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea8a04d22a0b2797)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea8a04d22a0b2797)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea8a04d22a0b2797)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea8a04d22a0b2797)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea8a04d22a0b2797)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea8a04d22a0b2797)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea8a04d22a0b2797)]
    fn native_ea8a04d22a0b2797(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea8a04d22a0b2797"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea8a04d22a0b2797(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA8A04D22A0B2797,
        GROUP_NAME,
        "count_rust_detailresponse_ea8a04d22a0b2797"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea8a04d22a0b2797)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea8a04d22a0b2797)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea8a04d22a0b2797)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea8a04d22a0b2797)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea8a04d22a0b2797)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea8a04d22a0b2797)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea8a04d22a0b2797)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea8a04d22a0b2797)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea8a04d22a0b2797)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea8a04d22a0b2797)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea8a04d22a0b2797)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea8a04d22a0b2797)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea8a04d22a0b2797)]
    fn rust_ea8a04d22a0b2797(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea8a04d22a0b2797"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea8a04d22a0b2797(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA8A04D22A0B2797,
        GROUP_NAME,
        "count_rust_detailresponse_ea8a04d22a0b2797"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea8a04d22a0b2797)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea8a04d22a0b2797)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea8a04d22a0b2797)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea8a04d22a0b2797)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea8a04d22a0b2797)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea8a04d22a0b2797)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea8a04d22a0b2797)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea8a04d22a0b2797)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea8a04d22a0b2797)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea8a04d22a0b2797)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea8a04d22a0b2797)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea8a04d22a0b2797)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea8a04d22a0b2797)]
    fn reference_ea8a04d22a0b2797(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea8a04d22a0b2797"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e3ee7dcb4905644(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6E3EE7DCB4905644, GROUP_NAME, "count_rust_z_6e3ee7dcb4905644")]
    #[bench::empty(args = (0usize), setup = setup_rust_6e3ee7dcb4905644)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e3ee7dcb4905644)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e3ee7dcb4905644)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e3ee7dcb4905644)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e3ee7dcb4905644)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e3ee7dcb4905644)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e3ee7dcb4905644)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e3ee7dcb4905644)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e3ee7dcb4905644)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e3ee7dcb4905644)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e3ee7dcb4905644)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e3ee7dcb4905644)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e3ee7dcb4905644)]
    fn rust_6e3ee7dcb4905644(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e3ee7dcb4905644"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e3ee7dcb4905644(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E3EE7DCB4905644,
        GROUP_NAME,
        "count_rust_z_6e3ee7dcb4905644"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e3ee7dcb4905644)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e3ee7dcb4905644)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e3ee7dcb4905644)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e3ee7dcb4905644)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e3ee7dcb4905644)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e3ee7dcb4905644)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e3ee7dcb4905644)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e3ee7dcb4905644)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e3ee7dcb4905644)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e3ee7dcb4905644)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e3ee7dcb4905644)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e3ee7dcb4905644)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e3ee7dcb4905644)]
    fn reference_6e3ee7dcb4905644(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e3ee7dcb4905644"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94fe2ebd7968730c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94FE2EBD7968730C,
        GROUP_NAME,
        "count_pcre_controller_w_controller_w_94fe2ebd7968730c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94fe2ebd7968730c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94fe2ebd7968730c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94fe2ebd7968730c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94fe2ebd7968730c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94fe2ebd7968730c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94fe2ebd7968730c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94fe2ebd7968730c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94fe2ebd7968730c)]
    #[bench::space_run(args = (8usize), setup = setup_native_94fe2ebd7968730c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94fe2ebd7968730c)]
    #[bench::alternating(args = (10usize), setup = setup_native_94fe2ebd7968730c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94fe2ebd7968730c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94fe2ebd7968730c)]
    fn native_94fe2ebd7968730c(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94fe2ebd7968730c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94fe2ebd7968730c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94FE2EBD7968730C,
        GROUP_NAME,
        "count_rust_controller_w_controller_w_94fe2ebd7968730c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94fe2ebd7968730c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94fe2ebd7968730c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94fe2ebd7968730c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94fe2ebd7968730c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94fe2ebd7968730c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94fe2ebd7968730c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94fe2ebd7968730c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94fe2ebd7968730c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94fe2ebd7968730c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94fe2ebd7968730c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94fe2ebd7968730c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94fe2ebd7968730c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94fe2ebd7968730c)]
    fn rust_94fe2ebd7968730c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94fe2ebd7968730c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94fe2ebd7968730c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94FE2EBD7968730C,
        GROUP_NAME,
        "count_rust_controller_w_controller_w_94fe2ebd7968730c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94fe2ebd7968730c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94fe2ebd7968730c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94fe2ebd7968730c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94fe2ebd7968730c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94fe2ebd7968730c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94fe2ebd7968730c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94fe2ebd7968730c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94fe2ebd7968730c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94fe2ebd7968730c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94fe2ebd7968730c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94fe2ebd7968730c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94fe2ebd7968730c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94fe2ebd7968730c)]
    fn reference_94fe2ebd7968730c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94fe2ebd7968730c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e2e2a4dd1a35ffc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E2E2A4DD1A35FFC,
        GROUP_NAME,
        "count_pcre_uploadedfile_d_1e2e2a4dd1a35ffc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e2e2a4dd1a35ffc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e2e2a4dd1a35ffc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e2e2a4dd1a35ffc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e2e2a4dd1a35ffc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e2e2a4dd1a35ffc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e2e2a4dd1a35ffc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e2e2a4dd1a35ffc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e2e2a4dd1a35ffc)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e2e2a4dd1a35ffc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e2e2a4dd1a35ffc)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e2e2a4dd1a35ffc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e2e2a4dd1a35ffc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e2e2a4dd1a35ffc)]
    fn native_1e2e2a4dd1a35ffc(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e2e2a4dd1a35ffc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e2e2a4dd1a35ffc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E2E2A4DD1A35FFC,
        GROUP_NAME,
        "count_rust_uploadedfile_d_1e2e2a4dd1a35ffc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e2e2a4dd1a35ffc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e2e2a4dd1a35ffc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e2e2a4dd1a35ffc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e2e2a4dd1a35ffc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e2e2a4dd1a35ffc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e2e2a4dd1a35ffc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e2e2a4dd1a35ffc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e2e2a4dd1a35ffc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e2e2a4dd1a35ffc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e2e2a4dd1a35ffc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e2e2a4dd1a35ffc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e2e2a4dd1a35ffc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e2e2a4dd1a35ffc)]
    fn rust_1e2e2a4dd1a35ffc(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e2e2a4dd1a35ffc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e2e2a4dd1a35ffc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E2E2A4DD1A35FFC,
        GROUP_NAME,
        "count_rust_uploadedfile_d_1e2e2a4dd1a35ffc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e2e2a4dd1a35ffc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e2e2a4dd1a35ffc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e2e2a4dd1a35ffc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e2e2a4dd1a35ffc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e2e2a4dd1a35ffc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e2e2a4dd1a35ffc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e2e2a4dd1a35ffc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e2e2a4dd1a35ffc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e2e2a4dd1a35ffc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e2e2a4dd1a35ffc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e2e2a4dd1a35ffc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e2e2a4dd1a35ffc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e2e2a4dd1a35ffc)]
    fn reference_1e2e2a4dd1a35ffc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e2e2a4dd1a35ffc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a0ef78a7c3f5e135(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A0EF78A7C3F5E135,
        GROUP_NAME,
        "count_pcre_template_name_a0ef78a7c3f5e135"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a0ef78a7c3f5e135)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a0ef78a7c3f5e135)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a0ef78a7c3f5e135)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a0ef78a7c3f5e135)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a0ef78a7c3f5e135)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a0ef78a7c3f5e135)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a0ef78a7c3f5e135)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a0ef78a7c3f5e135)]
    #[bench::space_run(args = (8usize), setup = setup_native_a0ef78a7c3f5e135)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a0ef78a7c3f5e135)]
    #[bench::alternating(args = (10usize), setup = setup_native_a0ef78a7c3f5e135)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a0ef78a7c3f5e135)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a0ef78a7c3f5e135)]
    fn native_a0ef78a7c3f5e135(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a0ef78a7c3f5e135"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0ef78a7c3f5e135(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0EF78A7C3F5E135,
        GROUP_NAME,
        "count_rust_template_name_a0ef78a7c3f5e135"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0ef78a7c3f5e135)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0ef78a7c3f5e135)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0ef78a7c3f5e135)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0ef78a7c3f5e135)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0ef78a7c3f5e135)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0ef78a7c3f5e135)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0ef78a7c3f5e135)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0ef78a7c3f5e135)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0ef78a7c3f5e135)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0ef78a7c3f5e135)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0ef78a7c3f5e135)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0ef78a7c3f5e135)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0ef78a7c3f5e135)]
    fn rust_a0ef78a7c3f5e135(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0ef78a7c3f5e135"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0ef78a7c3f5e135(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0EF78A7C3F5E135,
        GROUP_NAME,
        "count_rust_template_name_a0ef78a7c3f5e135"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0ef78a7c3f5e135)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0ef78a7c3f5e135)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0ef78a7c3f5e135)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0ef78a7c3f5e135)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0ef78a7c3f5e135)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0ef78a7c3f5e135)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0ef78a7c3f5e135)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0ef78a7c3f5e135)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0ef78a7c3f5e135)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0ef78a7c3f5e135)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0ef78a7c3f5e135)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0ef78a7c3f5e135)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0ef78a7c3f5e135)]
    fn reference_a0ef78a7c3f5e135(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0ef78a7c3f5e135"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e04cd90c926f7ea3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E04CD90C926F7EA3,
        GROUP_NAME,
        "count_pcre_pattern_e04cd90c926f7ea3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e04cd90c926f7ea3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e04cd90c926f7ea3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e04cd90c926f7ea3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e04cd90c926f7ea3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e04cd90c926f7ea3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e04cd90c926f7ea3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e04cd90c926f7ea3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e04cd90c926f7ea3)]
    #[bench::space_run(args = (8usize), setup = setup_native_e04cd90c926f7ea3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e04cd90c926f7ea3)]
    #[bench::alternating(args = (10usize), setup = setup_native_e04cd90c926f7ea3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e04cd90c926f7ea3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e04cd90c926f7ea3)]
    fn native_e04cd90c926f7ea3(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e04cd90c926f7ea3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e04cd90c926f7ea3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E04CD90C926F7EA3,
        GROUP_NAME,
        "count_rust_pattern_e04cd90c926f7ea3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e04cd90c926f7ea3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e04cd90c926f7ea3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e04cd90c926f7ea3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e04cd90c926f7ea3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e04cd90c926f7ea3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e04cd90c926f7ea3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e04cd90c926f7ea3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e04cd90c926f7ea3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e04cd90c926f7ea3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e04cd90c926f7ea3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e04cd90c926f7ea3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e04cd90c926f7ea3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e04cd90c926f7ea3)]
    fn rust_e04cd90c926f7ea3(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e04cd90c926f7ea3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e04cd90c926f7ea3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E04CD90C926F7EA3,
        GROUP_NAME,
        "count_rust_pattern_e04cd90c926f7ea3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e04cd90c926f7ea3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e04cd90c926f7ea3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e04cd90c926f7ea3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e04cd90c926f7ea3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e04cd90c926f7ea3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e04cd90c926f7ea3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e04cd90c926f7ea3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e04cd90c926f7ea3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e04cd90c926f7ea3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e04cd90c926f7ea3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e04cd90c926f7ea3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e04cd90c926f7ea3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e04cd90c926f7ea3)]
    fn reference_e04cd90c926f7ea3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e04cd90c926f7ea3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d96abd80b244e056(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D96ABD80B244E056,
        GROUP_NAME,
        "count_pcre_iex_a_za_z_d96abd80b244e056"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d96abd80b244e056)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d96abd80b244e056)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d96abd80b244e056)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d96abd80b244e056)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d96abd80b244e056)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d96abd80b244e056)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d96abd80b244e056)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d96abd80b244e056)]
    #[bench::space_run(args = (8usize), setup = setup_native_d96abd80b244e056)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d96abd80b244e056)]
    #[bench::alternating(args = (10usize), setup = setup_native_d96abd80b244e056)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d96abd80b244e056)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d96abd80b244e056)]
    fn native_d96abd80b244e056(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d96abd80b244e056"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d96abd80b244e056(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D96ABD80B244E056,
        GROUP_NAME,
        "count_rust_iex_a_za_z_d96abd80b244e056"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d96abd80b244e056)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d96abd80b244e056)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d96abd80b244e056)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d96abd80b244e056)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d96abd80b244e056)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d96abd80b244e056)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d96abd80b244e056)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d96abd80b244e056)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d96abd80b244e056)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d96abd80b244e056)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d96abd80b244e056)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d96abd80b244e056)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d96abd80b244e056)]
    fn rust_d96abd80b244e056(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d96abd80b244e056"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d96abd80b244e056(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D96ABD80B244E056,
        GROUP_NAME,
        "count_rust_iex_a_za_z_d96abd80b244e056"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d96abd80b244e056)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d96abd80b244e056)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d96abd80b244e056)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d96abd80b244e056)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d96abd80b244e056)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d96abd80b244e056)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d96abd80b244e056)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d96abd80b244e056)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d96abd80b244e056)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d96abd80b244e056)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d96abd80b244e056)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d96abd80b244e056)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d96abd80b244e056)]
    fn reference_d96abd80b244e056(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d96abd80b244e056"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98de19db21afdcaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_98DE19DB21AFDCAA, GROUP_NAME, "count_rust_a_d_98de19db21afdcaa")]
    #[bench::empty(args = (0usize), setup = setup_rust_98de19db21afdcaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98de19db21afdcaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98de19db21afdcaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98de19db21afdcaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98de19db21afdcaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98de19db21afdcaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98de19db21afdcaa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98de19db21afdcaa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98de19db21afdcaa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98de19db21afdcaa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98de19db21afdcaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98de19db21afdcaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98de19db21afdcaa)]
    fn rust_98de19db21afdcaa(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98de19db21afdcaa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98de19db21afdcaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98DE19DB21AFDCAA,
        GROUP_NAME,
        "count_rust_a_d_98de19db21afdcaa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98de19db21afdcaa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98de19db21afdcaa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98de19db21afdcaa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98de19db21afdcaa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98de19db21afdcaa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98de19db21afdcaa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98de19db21afdcaa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98de19db21afdcaa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98de19db21afdcaa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98de19db21afdcaa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98de19db21afdcaa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98de19db21afdcaa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98de19db21afdcaa)]
    fn reference_98de19db21afdcaa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98de19db21afdcaa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a65ebf039032ad8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4A65EBF039032AD8, GROUP_NAME, "count_rust_a_d_z_4a65ebf039032ad8")]
    #[bench::empty(args = (0usize), setup = setup_rust_4a65ebf039032ad8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a65ebf039032ad8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a65ebf039032ad8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a65ebf039032ad8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a65ebf039032ad8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a65ebf039032ad8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a65ebf039032ad8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a65ebf039032ad8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a65ebf039032ad8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a65ebf039032ad8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a65ebf039032ad8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a65ebf039032ad8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a65ebf039032ad8)]
    fn rust_4a65ebf039032ad8(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a65ebf039032ad8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a65ebf039032ad8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A65EBF039032AD8,
        GROUP_NAME,
        "count_rust_a_d_z_4a65ebf039032ad8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a65ebf039032ad8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a65ebf039032ad8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a65ebf039032ad8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a65ebf039032ad8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a65ebf039032ad8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a65ebf039032ad8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a65ebf039032ad8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a65ebf039032ad8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a65ebf039032ad8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a65ebf039032ad8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a65ebf039032ad8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a65ebf039032ad8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a65ebf039032ad8)]
    fn reference_4a65ebf039032ad8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a65ebf039032ad8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb6e392f3155ea8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FB6E392F3155EA8C, GROUP_NAME, "count_rust_a_fb6e392f3155ea8c")]
    #[bench::empty(args = (0usize), setup = setup_rust_fb6e392f3155ea8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb6e392f3155ea8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb6e392f3155ea8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb6e392f3155ea8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb6e392f3155ea8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb6e392f3155ea8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb6e392f3155ea8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb6e392f3155ea8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb6e392f3155ea8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb6e392f3155ea8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb6e392f3155ea8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb6e392f3155ea8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb6e392f3155ea8c)]
    fn rust_fb6e392f3155ea8c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb6e392f3155ea8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb6e392f3155ea8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB6E392F3155EA8C,
        GROUP_NAME,
        "count_rust_a_fb6e392f3155ea8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb6e392f3155ea8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb6e392f3155ea8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb6e392f3155ea8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb6e392f3155ea8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb6e392f3155ea8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb6e392f3155ea8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb6e392f3155ea8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb6e392f3155ea8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb6e392f3155ea8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb6e392f3155ea8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb6e392f3155ea8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb6e392f3155ea8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb6e392f3155ea8c)]
    fn reference_fb6e392f3155ea8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb6e392f3155ea8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da30f26a52a7e86b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DA30F26A52A7E86B, GROUP_NAME, "count_rust_a_w_z_da30f26a52a7e86b")]
    #[bench::empty(args = (0usize), setup = setup_rust_da30f26a52a7e86b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da30f26a52a7e86b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da30f26a52a7e86b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da30f26a52a7e86b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da30f26a52a7e86b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da30f26a52a7e86b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da30f26a52a7e86b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da30f26a52a7e86b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da30f26a52a7e86b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da30f26a52a7e86b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da30f26a52a7e86b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da30f26a52a7e86b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da30f26a52a7e86b)]
    fn rust_da30f26a52a7e86b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da30f26a52a7e86b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da30f26a52a7e86b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA30F26A52A7E86B,
        GROUP_NAME,
        "count_rust_a_w_z_da30f26a52a7e86b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da30f26a52a7e86b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da30f26a52a7e86b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da30f26a52a7e86b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da30f26a52a7e86b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da30f26a52a7e86b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da30f26a52a7e86b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da30f26a52a7e86b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da30f26a52a7e86b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da30f26a52a7e86b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da30f26a52a7e86b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da30f26a52a7e86b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da30f26a52a7e86b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da30f26a52a7e86b)]
    fn reference_da30f26a52a7e86b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da30f26a52a7e86b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f917196eb05a86f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F917196EB05A86F,
        GROUP_NAME,
        "count_rust_a_d_d_3_6f917196eb05a86f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f917196eb05a86f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f917196eb05a86f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f917196eb05a86f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f917196eb05a86f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f917196eb05a86f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f917196eb05a86f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f917196eb05a86f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f917196eb05a86f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f917196eb05a86f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f917196eb05a86f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f917196eb05a86f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f917196eb05a86f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f917196eb05a86f)]
    fn rust_6f917196eb05a86f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f917196eb05a86f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f917196eb05a86f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F917196EB05A86F,
        GROUP_NAME,
        "count_rust_a_d_d_3_6f917196eb05a86f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f917196eb05a86f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f917196eb05a86f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f917196eb05a86f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f917196eb05a86f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f917196eb05a86f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f917196eb05a86f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f917196eb05a86f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f917196eb05a86f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f917196eb05a86f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f917196eb05a86f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f917196eb05a86f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f917196eb05a86f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f917196eb05a86f)]
    fn reference_6f917196eb05a86f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f917196eb05a86f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_362f20bf57ac3c55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_362F20BF57AC3C55, GROUP_NAME, "count_rust_a_z_362f20bf57ac3c55")]
    #[bench::empty(args = (0usize), setup = setup_rust_362f20bf57ac3c55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_362f20bf57ac3c55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_362f20bf57ac3c55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_362f20bf57ac3c55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_362f20bf57ac3c55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_362f20bf57ac3c55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_362f20bf57ac3c55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_362f20bf57ac3c55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_362f20bf57ac3c55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_362f20bf57ac3c55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_362f20bf57ac3c55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_362f20bf57ac3c55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_362f20bf57ac3c55)]
    fn rust_362f20bf57ac3c55(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_362f20bf57ac3c55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_362f20bf57ac3c55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_362F20BF57AC3C55,
        GROUP_NAME,
        "count_rust_a_z_362f20bf57ac3c55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_362f20bf57ac3c55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_362f20bf57ac3c55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_362f20bf57ac3c55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_362f20bf57ac3c55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_362f20bf57ac3c55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_362f20bf57ac3c55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_362f20bf57ac3c55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_362f20bf57ac3c55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_362f20bf57ac3c55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_362f20bf57ac3c55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_362f20bf57ac3c55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_362f20bf57ac3c55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_362f20bf57ac3c55)]
    fn reference_362f20bf57ac3c55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_362f20bf57ac3c55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ed062da99646404(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8ED062DA99646404, GROUP_NAME, "count_rust_a_w_8ed062da99646404")]
    #[bench::empty(args = (0usize), setup = setup_rust_8ed062da99646404)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ed062da99646404)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ed062da99646404)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ed062da99646404)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ed062da99646404)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ed062da99646404)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ed062da99646404)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ed062da99646404)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ed062da99646404)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ed062da99646404)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ed062da99646404)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ed062da99646404)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ed062da99646404)]
    fn rust_8ed062da99646404(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ed062da99646404"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ed062da99646404(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8ED062DA99646404,
        GROUP_NAME,
        "count_rust_a_w_8ed062da99646404"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ed062da99646404)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ed062da99646404)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ed062da99646404)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ed062da99646404)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ed062da99646404)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ed062da99646404)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ed062da99646404)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ed062da99646404)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ed062da99646404)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ed062da99646404)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ed062da99646404)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ed062da99646404)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ed062da99646404)]
    fn reference_8ed062da99646404(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ed062da99646404"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60a000f3ccf268b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_60A000F3CCF268B9, GROUP_NAME, "count_rust_a_z_60a000f3ccf268b9")]
    #[bench::empty(args = (0usize), setup = setup_rust_60a000f3ccf268b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60a000f3ccf268b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60a000f3ccf268b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60a000f3ccf268b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60a000f3ccf268b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60a000f3ccf268b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60a000f3ccf268b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60a000f3ccf268b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60a000f3ccf268b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60a000f3ccf268b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60a000f3ccf268b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60a000f3ccf268b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60a000f3ccf268b9)]
    fn rust_60a000f3ccf268b9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60a000f3ccf268b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60a000f3ccf268b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60A000F3CCF268B9,
        GROUP_NAME,
        "count_rust_a_z_60a000f3ccf268b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60a000f3ccf268b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60a000f3ccf268b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60a000f3ccf268b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60a000f3ccf268b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60a000f3ccf268b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60a000f3ccf268b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60a000f3ccf268b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60a000f3ccf268b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60a000f3ccf268b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60a000f3ccf268b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60a000f3ccf268b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60a000f3ccf268b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60a000f3ccf268b9)]
    fn reference_60a000f3ccf268b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60a000f3ccf268b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41be4e3903922854(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41BE4E3903922854,
        GROUP_NAME,
        "count_rust_a_upper_d_z_41be4e3903922854"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41be4e3903922854)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41be4e3903922854)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41be4e3903922854)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41be4e3903922854)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41be4e3903922854)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41be4e3903922854)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41be4e3903922854)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41be4e3903922854)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41be4e3903922854)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41be4e3903922854)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41be4e3903922854)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41be4e3903922854)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41be4e3903922854)]
    fn rust_41be4e3903922854(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41be4e3903922854"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41be4e3903922854(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41BE4E3903922854,
        GROUP_NAME,
        "count_rust_a_upper_d_z_41be4e3903922854"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41be4e3903922854)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41be4e3903922854)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41be4e3903922854)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41be4e3903922854)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41be4e3903922854)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41be4e3903922854)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41be4e3903922854)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41be4e3903922854)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41be4e3903922854)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41be4e3903922854)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41be4e3903922854)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41be4e3903922854)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41be4e3903922854)]
    fn reference_41be4e3903922854(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41be4e3903922854"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_546dead507681b48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_546DEAD507681B48, GROUP_NAME, "count_rust_a_w_z_546dead507681b48")]
    #[bench::empty(args = (0usize), setup = setup_rust_546dead507681b48)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_546dead507681b48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_546dead507681b48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_546dead507681b48)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_546dead507681b48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_546dead507681b48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_546dead507681b48)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_546dead507681b48)]
    #[bench::space_run(args = (8usize), setup = setup_rust_546dead507681b48)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_546dead507681b48)]
    #[bench::alternating(args = (10usize), setup = setup_rust_546dead507681b48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_546dead507681b48)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_546dead507681b48)]
    fn rust_546dead507681b48(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_546dead507681b48"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_546dead507681b48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_546DEAD507681B48,
        GROUP_NAME,
        "count_rust_a_w_z_546dead507681b48"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_546dead507681b48)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_546dead507681b48)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_546dead507681b48)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_546dead507681b48)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_546dead507681b48)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_546dead507681b48)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_546dead507681b48)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_546dead507681b48)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_546dead507681b48)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_546dead507681b48)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_546dead507681b48)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_546dead507681b48)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_546dead507681b48)]
    fn reference_546dead507681b48(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_546dead507681b48"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54b99414d51aa5d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54B99414D51AA5D2,
        GROUP_NAME,
        "count_rust_a_s_export_z_54b99414d51aa5d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54b99414d51aa5d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54b99414d51aa5d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54b99414d51aa5d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54b99414d51aa5d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54b99414d51aa5d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54b99414d51aa5d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54b99414d51aa5d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54b99414d51aa5d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54b99414d51aa5d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54b99414d51aa5d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54b99414d51aa5d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54b99414d51aa5d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54b99414d51aa5d2)]
    fn rust_54b99414d51aa5d2(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54b99414d51aa5d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54b99414d51aa5d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54B99414D51AA5D2,
        GROUP_NAME,
        "count_rust_a_s_export_z_54b99414d51aa5d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54b99414d51aa5d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54b99414d51aa5d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54b99414d51aa5d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54b99414d51aa5d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54b99414d51aa5d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54b99414d51aa5d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54b99414d51aa5d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54b99414d51aa5d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54b99414d51aa5d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54b99414d51aa5d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54b99414d51aa5d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54b99414d51aa5d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54b99414d51aa5d2)]
    fn reference_54b99414d51aa5d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54b99414d51aa5d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3b7417cb72853c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3B7417CB72853C0,
        GROUP_NAME,
        "count_rust_a_s_version_z_a3b7417cb72853c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3b7417cb72853c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3b7417cb72853c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3b7417cb72853c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3b7417cb72853c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3b7417cb72853c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3b7417cb72853c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3b7417cb72853c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3b7417cb72853c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3b7417cb72853c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3b7417cb72853c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3b7417cb72853c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3b7417cb72853c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3b7417cb72853c0)]
    fn rust_a3b7417cb72853c0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3b7417cb72853c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3b7417cb72853c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3B7417CB72853C0,
        GROUP_NAME,
        "count_rust_a_s_version_z_a3b7417cb72853c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3b7417cb72853c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3b7417cb72853c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3b7417cb72853c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3b7417cb72853c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3b7417cb72853c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3b7417cb72853c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3b7417cb72853c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3b7417cb72853c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3b7417cb72853c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3b7417cb72853c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3b7417cb72853c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3b7417cb72853c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3b7417cb72853c0)]
    fn reference_a3b7417cb72853c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3b7417cb72853c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9d4420b77a070ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9D4420B77A070AB,
        GROUP_NAME,
        "count_rust_a_lower_d_z_e9d4420b77a070ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9d4420b77a070ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9d4420b77a070ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9d4420b77a070ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9d4420b77a070ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9d4420b77a070ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9d4420b77a070ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9d4420b77a070ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9d4420b77a070ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9d4420b77a070ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9d4420b77a070ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9d4420b77a070ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9d4420b77a070ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9d4420b77a070ab)]
    fn rust_e9d4420b77a070ab(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9d4420b77a070ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9d4420b77a070ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9D4420B77A070AB,
        GROUP_NAME,
        "count_rust_a_lower_d_z_e9d4420b77a070ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9d4420b77a070ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9d4420b77a070ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9d4420b77a070ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9d4420b77a070ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9d4420b77a070ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9d4420b77a070ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9d4420b77a070ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9d4420b77a070ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9d4420b77a070ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9d4420b77a070ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9d4420b77a070ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9d4420b77a070ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9d4420b77a070ab)]
    fn reference_e9d4420b77a070ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9d4420b77a070ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef1d02c0cbbe5939(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF1D02C0CBBE5939,
        GROUP_NAME,
        "count_rust_a_v_d_z_ef1d02c0cbbe5939"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef1d02c0cbbe5939)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef1d02c0cbbe5939)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef1d02c0cbbe5939)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef1d02c0cbbe5939)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef1d02c0cbbe5939)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef1d02c0cbbe5939)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef1d02c0cbbe5939)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef1d02c0cbbe5939)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef1d02c0cbbe5939)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef1d02c0cbbe5939)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef1d02c0cbbe5939)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef1d02c0cbbe5939)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef1d02c0cbbe5939)]
    fn rust_ef1d02c0cbbe5939(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef1d02c0cbbe5939"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef1d02c0cbbe5939(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF1D02C0CBBE5939,
        GROUP_NAME,
        "count_rust_a_v_d_z_ef1d02c0cbbe5939"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef1d02c0cbbe5939)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef1d02c0cbbe5939)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef1d02c0cbbe5939)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef1d02c0cbbe5939)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef1d02c0cbbe5939)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef1d02c0cbbe5939)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef1d02c0cbbe5939)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef1d02c0cbbe5939)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef1d02c0cbbe5939)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef1d02c0cbbe5939)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef1d02c0cbbe5939)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef1d02c0cbbe5939)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef1d02c0cbbe5939)]
    fn reference_ef1d02c0cbbe5939(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef1d02c0cbbe5939"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_255cb16bfd9764c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_255CB16BFD9764C4, GROUP_NAME, "count_rust_a_w_b_255cb16bfd9764c4")]
    #[bench::empty(args = (0usize), setup = setup_rust_255cb16bfd9764c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_255cb16bfd9764c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_255cb16bfd9764c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_255cb16bfd9764c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_255cb16bfd9764c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_255cb16bfd9764c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_255cb16bfd9764c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_255cb16bfd9764c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_255cb16bfd9764c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_255cb16bfd9764c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_255cb16bfd9764c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_255cb16bfd9764c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_255cb16bfd9764c4)]
    fn rust_255cb16bfd9764c4(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_255cb16bfd9764c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_255cb16bfd9764c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_255CB16BFD9764C4,
        GROUP_NAME,
        "count_rust_a_w_b_255cb16bfd9764c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_255cb16bfd9764c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_255cb16bfd9764c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_255cb16bfd9764c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_255cb16bfd9764c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_255cb16bfd9764c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_255cb16bfd9764c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_255cb16bfd9764c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_255cb16bfd9764c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_255cb16bfd9764c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_255cb16bfd9764c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_255cb16bfd9764c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_255cb16bfd9764c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_255cb16bfd9764c4)]
    fn reference_255cb16bfd9764c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_255cb16bfd9764c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16086248fdac209e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_16086248FDAC209E, GROUP_NAME, "count_rust_a_n_n_16086248fdac209e")]
    #[bench::empty(args = (0usize), setup = setup_rust_16086248fdac209e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16086248fdac209e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16086248fdac209e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16086248fdac209e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16086248fdac209e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16086248fdac209e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16086248fdac209e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16086248fdac209e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16086248fdac209e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16086248fdac209e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16086248fdac209e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16086248fdac209e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16086248fdac209e)]
    fn rust_16086248fdac209e(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16086248fdac209e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16086248fdac209e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16086248FDAC209E,
        GROUP_NAME,
        "count_rust_a_n_n_16086248fdac209e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16086248fdac209e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16086248fdac209e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16086248fdac209e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16086248fdac209e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16086248fdac209e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16086248fdac209e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16086248fdac209e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16086248fdac209e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16086248fdac209e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16086248fdac209e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16086248fdac209e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16086248fdac209e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16086248fdac209e)]
    fn reference_16086248fdac209e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16086248fdac209e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16357a720bac8417(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16357A720BAC8417,
        GROUP_NAME,
        "count_rust_a_qx_s_16357a720bac8417"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16357a720bac8417)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16357a720bac8417)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16357a720bac8417)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16357a720bac8417)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16357a720bac8417)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16357a720bac8417)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16357a720bac8417)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16357a720bac8417)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16357a720bac8417)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16357a720bac8417)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16357a720bac8417)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16357a720bac8417)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16357a720bac8417)]
    fn rust_16357a720bac8417(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16357a720bac8417"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16357a720bac8417(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16357A720BAC8417,
        GROUP_NAME,
        "count_rust_a_qx_s_16357a720bac8417"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16357a720bac8417)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16357a720bac8417)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16357a720bac8417)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16357a720bac8417)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16357a720bac8417)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16357a720bac8417)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16357a720bac8417)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16357a720bac8417)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16357a720bac8417)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16357a720bac8417)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16357a720bac8417)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16357a720bac8417)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16357a720bac8417)]
    fn reference_16357a720bac8417(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16357a720bac8417"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20167ec236d16752(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_20167EC236D16752, GROUP_NAME, "count_rust_perl_20167ec236d16752")]
    #[bench::empty(args = (0usize), setup = setup_rust_20167ec236d16752)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20167ec236d16752)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20167ec236d16752)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20167ec236d16752)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20167ec236d16752)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20167ec236d16752)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20167ec236d16752)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20167ec236d16752)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20167ec236d16752)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20167ec236d16752)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20167ec236d16752)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20167ec236d16752)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20167ec236d16752)]
    fn rust_20167ec236d16752(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20167ec236d16752"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20167ec236d16752(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20167EC236D16752,
        GROUP_NAME,
        "count_rust_perl_20167ec236d16752"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20167ec236d16752)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20167ec236d16752)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20167ec236d16752)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20167ec236d16752)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20167ec236d16752)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20167ec236d16752)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20167ec236d16752)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20167ec236d16752)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20167ec236d16752)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20167ec236d16752)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20167ec236d16752)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20167ec236d16752)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20167ec236d16752)]
    fn reference_20167ec236d16752(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20167ec236d16752"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5e220a33cb6537b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5E220A33CB6537B,
        GROUP_NAME,
        "count_rust_a_perl_e5e220a33cb6537b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5e220a33cb6537b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5e220a33cb6537b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5e220a33cb6537b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5e220a33cb6537b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5e220a33cb6537b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5e220a33cb6537b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5e220a33cb6537b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5e220a33cb6537b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5e220a33cb6537b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5e220a33cb6537b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5e220a33cb6537b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5e220a33cb6537b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5e220a33cb6537b)]
    fn rust_e5e220a33cb6537b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5e220a33cb6537b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5e220a33cb6537b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5E220A33CB6537B,
        GROUP_NAME,
        "count_rust_a_perl_e5e220a33cb6537b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5e220a33cb6537b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5e220a33cb6537b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5e220a33cb6537b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5e220a33cb6537b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5e220a33cb6537b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5e220a33cb6537b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5e220a33cb6537b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5e220a33cb6537b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5e220a33cb6537b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5e220a33cb6537b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5e220a33cb6537b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5e220a33cb6537b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5e220a33cb6537b)]
    fn reference_e5e220a33cb6537b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5e220a33cb6537b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_426788fcb4faff58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_426788FCB4FAFF58,
        GROUP_NAME,
        "count_rust_a_s_w_z_426788fcb4faff58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_426788fcb4faff58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_426788fcb4faff58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_426788fcb4faff58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_426788fcb4faff58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_426788fcb4faff58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_426788fcb4faff58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_426788fcb4faff58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_426788fcb4faff58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_426788fcb4faff58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_426788fcb4faff58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_426788fcb4faff58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_426788fcb4faff58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_426788fcb4faff58)]
    fn rust_426788fcb4faff58(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_426788fcb4faff58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_426788fcb4faff58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_426788FCB4FAFF58,
        GROUP_NAME,
        "count_rust_a_s_w_z_426788fcb4faff58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_426788fcb4faff58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_426788fcb4faff58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_426788fcb4faff58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_426788fcb4faff58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_426788fcb4faff58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_426788fcb4faff58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_426788fcb4faff58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_426788fcb4faff58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_426788fcb4faff58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_426788fcb4faff58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_426788fcb4faff58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_426788fcb4faff58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_426788fcb4faff58)]
    fn reference_426788fcb4faff58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_426788fcb4faff58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_426d51b9053fd76e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_426D51B9053FD76E, GROUP_NAME, "count_rust_a_w_s_426d51b9053fd76e")]
    #[bench::empty(args = (0usize), setup = setup_rust_426d51b9053fd76e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_426d51b9053fd76e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_426d51b9053fd76e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_426d51b9053fd76e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_426d51b9053fd76e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_426d51b9053fd76e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_426d51b9053fd76e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_426d51b9053fd76e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_426d51b9053fd76e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_426d51b9053fd76e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_426d51b9053fd76e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_426d51b9053fd76e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_426d51b9053fd76e)]
    fn rust_426d51b9053fd76e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_426d51b9053fd76e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_426d51b9053fd76e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_426D51B9053FD76E,
        GROUP_NAME,
        "count_rust_a_w_s_426d51b9053fd76e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_426d51b9053fd76e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_426d51b9053fd76e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_426d51b9053fd76e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_426d51b9053fd76e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_426d51b9053fd76e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_426d51b9053fd76e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_426d51b9053fd76e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_426d51b9053fd76e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_426d51b9053fd76e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_426d51b9053fd76e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_426d51b9053fd76e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_426d51b9053fd76e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_426d51b9053fd76e)]
    fn reference_426d51b9053fd76e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_426d51b9053fd76e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d0116c46fc9a082(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D0116C46FC9A082,
        GROUP_NAME,
        "count_rust_a_lower_d_5d0116c46fc9a082"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d0116c46fc9a082)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d0116c46fc9a082)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d0116c46fc9a082)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d0116c46fc9a082)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d0116c46fc9a082)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d0116c46fc9a082)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d0116c46fc9a082)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d0116c46fc9a082)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d0116c46fc9a082)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d0116c46fc9a082)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d0116c46fc9a082)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d0116c46fc9a082)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d0116c46fc9a082)]
    fn rust_5d0116c46fc9a082(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d0116c46fc9a082"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d0116c46fc9a082(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D0116C46FC9A082,
        GROUP_NAME,
        "count_rust_a_lower_d_5d0116c46fc9a082"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d0116c46fc9a082)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d0116c46fc9a082)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d0116c46fc9a082)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d0116c46fc9a082)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d0116c46fc9a082)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d0116c46fc9a082)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d0116c46fc9a082)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d0116c46fc9a082)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d0116c46fc9a082)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d0116c46fc9a082)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d0116c46fc9a082)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d0116c46fc9a082)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d0116c46fc9a082)]
    fn reference_5d0116c46fc9a082(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d0116c46fc9a082"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75e9a1293d539ddb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75E9A1293D539DDB,
        GROUP_NAME,
        "count_rust_a_upper_d_75e9a1293d539ddb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75e9a1293d539ddb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75e9a1293d539ddb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75e9a1293d539ddb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75e9a1293d539ddb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75e9a1293d539ddb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75e9a1293d539ddb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75e9a1293d539ddb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75e9a1293d539ddb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75e9a1293d539ddb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75e9a1293d539ddb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75e9a1293d539ddb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75e9a1293d539ddb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75e9a1293d539ddb)]
    fn rust_75e9a1293d539ddb(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75e9a1293d539ddb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75e9a1293d539ddb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75E9A1293D539DDB,
        GROUP_NAME,
        "count_rust_a_upper_d_75e9a1293d539ddb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75e9a1293d539ddb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75e9a1293d539ddb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75e9a1293d539ddb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75e9a1293d539ddb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75e9a1293d539ddb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75e9a1293d539ddb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75e9a1293d539ddb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75e9a1293d539ddb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75e9a1293d539ddb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75e9a1293d539ddb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75e9a1293d539ddb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75e9a1293d539ddb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75e9a1293d539ddb)]
    fn reference_75e9a1293d539ddb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75e9a1293d539ddb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e675940406205553(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E675940406205553,
        GROUP_NAME,
        "count_rust_a_1_9_d_e675940406205553"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e675940406205553)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e675940406205553)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e675940406205553)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e675940406205553)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e675940406205553)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e675940406205553)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e675940406205553)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e675940406205553)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e675940406205553)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e675940406205553)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e675940406205553)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e675940406205553)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e675940406205553)]
    fn rust_e675940406205553(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e675940406205553"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e675940406205553(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E675940406205553,
        GROUP_NAME,
        "count_rust_a_1_9_d_e675940406205553"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e675940406205553)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e675940406205553)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e675940406205553)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e675940406205553)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e675940406205553)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e675940406205553)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e675940406205553)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e675940406205553)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e675940406205553)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e675940406205553)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e675940406205553)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e675940406205553)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e675940406205553)]
    fn reference_e675940406205553(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e675940406205553"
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
                criterion::BenchmarkId::new(NATIVE_A3F1337A04C5B91D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3f1337a04c5b91d(regime);
                    bencher.iter(|| native_a3f1337a04c5b91d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3F1337A04C5B91D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3f1337a04c5b91d(regime);
                    bencher.iter(|| rust_a3f1337a04c5b91d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3F1337A04C5B91D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3f1337a04c5b91d(regime);
                    bencher.iter(|| reference_a3f1337a04c5b91d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA8A04D22A0B2797.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea8a04d22a0b2797(regime);
                    bencher.iter(|| native_ea8a04d22a0b2797(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA8A04D22A0B2797.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea8a04d22a0b2797(regime);
                    bencher.iter(|| rust_ea8a04d22a0b2797(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA8A04D22A0B2797.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea8a04d22a0b2797(regime);
                    bencher.iter(|| reference_ea8a04d22a0b2797(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E3EE7DCB4905644.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e3ee7dcb4905644(regime);
                    bencher.iter(|| rust_6e3ee7dcb4905644(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E3EE7DCB4905644.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e3ee7dcb4905644(regime);
                    bencher.iter(|| reference_6e3ee7dcb4905644(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94FE2EBD7968730C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94fe2ebd7968730c(regime);
                    bencher.iter(|| native_94fe2ebd7968730c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94FE2EBD7968730C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94fe2ebd7968730c(regime);
                    bencher.iter(|| rust_94fe2ebd7968730c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94FE2EBD7968730C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94fe2ebd7968730c(regime);
                    bencher.iter(|| reference_94fe2ebd7968730c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E2E2A4DD1A35FFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e2e2a4dd1a35ffc(regime);
                    bencher.iter(|| native_1e2e2a4dd1a35ffc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E2E2A4DD1A35FFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e2e2a4dd1a35ffc(regime);
                    bencher.iter(|| rust_1e2e2a4dd1a35ffc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E2E2A4DD1A35FFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e2e2a4dd1a35ffc(regime);
                    bencher.iter(|| reference_1e2e2a4dd1a35ffc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A0EF78A7C3F5E135.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a0ef78a7c3f5e135(regime);
                    bencher.iter(|| native_a0ef78a7c3f5e135(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0EF78A7C3F5E135.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0ef78a7c3f5e135(regime);
                    bencher.iter(|| rust_a0ef78a7c3f5e135(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0EF78A7C3F5E135.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0ef78a7c3f5e135(regime);
                    bencher.iter(|| reference_a0ef78a7c3f5e135(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E04CD90C926F7EA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e04cd90c926f7ea3(regime);
                    bencher.iter(|| native_e04cd90c926f7ea3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E04CD90C926F7EA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e04cd90c926f7ea3(regime);
                    bencher.iter(|| rust_e04cd90c926f7ea3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E04CD90C926F7EA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e04cd90c926f7ea3(regime);
                    bencher.iter(|| reference_e04cd90c926f7ea3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D96ABD80B244E056.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d96abd80b244e056(regime);
                    bencher.iter(|| native_d96abd80b244e056(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D96ABD80B244E056.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d96abd80b244e056(regime);
                    bencher.iter(|| rust_d96abd80b244e056(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D96ABD80B244E056.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d96abd80b244e056(regime);
                    bencher.iter(|| reference_d96abd80b244e056(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98DE19DB21AFDCAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98de19db21afdcaa(regime);
                    bencher.iter(|| rust_98de19db21afdcaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98DE19DB21AFDCAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98de19db21afdcaa(regime);
                    bencher.iter(|| reference_98de19db21afdcaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A65EBF039032AD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a65ebf039032ad8(regime);
                    bencher.iter(|| rust_4a65ebf039032ad8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A65EBF039032AD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a65ebf039032ad8(regime);
                    bencher.iter(|| reference_4a65ebf039032ad8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB6E392F3155EA8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb6e392f3155ea8c(regime);
                    bencher.iter(|| rust_fb6e392f3155ea8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB6E392F3155EA8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb6e392f3155ea8c(regime);
                    bencher.iter(|| reference_fb6e392f3155ea8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA30F26A52A7E86B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da30f26a52a7e86b(regime);
                    bencher.iter(|| rust_da30f26a52a7e86b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA30F26A52A7E86B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da30f26a52a7e86b(regime);
                    bencher.iter(|| reference_da30f26a52a7e86b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F917196EB05A86F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f917196eb05a86f(regime);
                    bencher.iter(|| rust_6f917196eb05a86f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F917196EB05A86F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f917196eb05a86f(regime);
                    bencher.iter(|| reference_6f917196eb05a86f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_362F20BF57AC3C55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_362f20bf57ac3c55(regime);
                    bencher.iter(|| rust_362f20bf57ac3c55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_362F20BF57AC3C55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_362f20bf57ac3c55(regime);
                    bencher.iter(|| reference_362f20bf57ac3c55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8ED062DA99646404.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ed062da99646404(regime);
                    bencher.iter(|| rust_8ed062da99646404(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8ED062DA99646404.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ed062da99646404(regime);
                    bencher.iter(|| reference_8ed062da99646404(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60A000F3CCF268B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60a000f3ccf268b9(regime);
                    bencher.iter(|| rust_60a000f3ccf268b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60A000F3CCF268B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60a000f3ccf268b9(regime);
                    bencher.iter(|| reference_60a000f3ccf268b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41BE4E3903922854.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41be4e3903922854(regime);
                    bencher.iter(|| rust_41be4e3903922854(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41BE4E3903922854.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41be4e3903922854(regime);
                    bencher.iter(|| reference_41be4e3903922854(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_546DEAD507681B48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_546dead507681b48(regime);
                    bencher.iter(|| rust_546dead507681b48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_546DEAD507681B48.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_546dead507681b48(regime);
                    bencher.iter(|| reference_546dead507681b48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54B99414D51AA5D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54b99414d51aa5d2(regime);
                    bencher.iter(|| rust_54b99414d51aa5d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54B99414D51AA5D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54b99414d51aa5d2(regime);
                    bencher.iter(|| reference_54b99414d51aa5d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3B7417CB72853C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3b7417cb72853c0(regime);
                    bencher.iter(|| rust_a3b7417cb72853c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3B7417CB72853C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3b7417cb72853c0(regime);
                    bencher.iter(|| reference_a3b7417cb72853c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9D4420B77A070AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9d4420b77a070ab(regime);
                    bencher.iter(|| rust_e9d4420b77a070ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9D4420B77A070AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9d4420b77a070ab(regime);
                    bencher.iter(|| reference_e9d4420b77a070ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF1D02C0CBBE5939.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef1d02c0cbbe5939(regime);
                    bencher.iter(|| rust_ef1d02c0cbbe5939(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF1D02C0CBBE5939.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef1d02c0cbbe5939(regime);
                    bencher.iter(|| reference_ef1d02c0cbbe5939(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_255CB16BFD9764C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_255cb16bfd9764c4(regime);
                    bencher.iter(|| rust_255cb16bfd9764c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_255CB16BFD9764C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_255cb16bfd9764c4(regime);
                    bencher.iter(|| reference_255cb16bfd9764c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16086248FDAC209E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16086248fdac209e(regime);
                    bencher.iter(|| rust_16086248fdac209e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16086248FDAC209E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16086248fdac209e(regime);
                    bencher.iter(|| reference_16086248fdac209e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16357A720BAC8417.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16357a720bac8417(regime);
                    bencher.iter(|| rust_16357a720bac8417(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16357A720BAC8417.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16357a720bac8417(regime);
                    bencher.iter(|| reference_16357a720bac8417(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20167EC236D16752.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20167ec236d16752(regime);
                    bencher.iter(|| rust_20167ec236d16752(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20167EC236D16752.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20167ec236d16752(regime);
                    bencher.iter(|| reference_20167ec236d16752(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5E220A33CB6537B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5e220a33cb6537b(regime);
                    bencher.iter(|| rust_e5e220a33cb6537b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5E220A33CB6537B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5e220a33cb6537b(regime);
                    bencher.iter(|| reference_e5e220a33cb6537b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_426788FCB4FAFF58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_426788fcb4faff58(regime);
                    bencher.iter(|| rust_426788fcb4faff58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_426788FCB4FAFF58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_426788fcb4faff58(regime);
                    bencher.iter(|| reference_426788fcb4faff58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_426D51B9053FD76E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_426d51b9053fd76e(regime);
                    bencher.iter(|| rust_426d51b9053fd76e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_426D51B9053FD76E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_426d51b9053fd76e(regime);
                    bencher.iter(|| reference_426d51b9053fd76e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D0116C46FC9A082.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d0116c46fc9a082(regime);
                    bencher.iter(|| rust_5d0116c46fc9a082(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D0116C46FC9A082.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d0116c46fc9a082(regime);
                    bencher.iter(|| reference_5d0116c46fc9a082(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75E9A1293D539DDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75e9a1293d539ddb(regime);
                    bencher.iter(|| rust_75e9a1293d539ddb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75E9A1293D539DDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75e9a1293d539ddb(regime);
                    bencher.iter(|| reference_75e9a1293d539ddb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E675940406205553.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e675940406205553(regime);
                    bencher.iter(|| rust_e675940406205553(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E675940406205553.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e675940406205553(regime);
                    bencher.iter(|| reference_e675940406205553(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_A3F1337A04C5B91D , RUST_A3F1337A04C5B91D , REFERENCE_A3F1337A04C5B91D , NATIVE_EA8A04D22A0B2797 , RUST_EA8A04D22A0B2797 , REFERENCE_EA8A04D22A0B2797 , RUST_6E3EE7DCB4905644 , REFERENCE_6E3EE7DCB4905644 , NATIVE_94FE2EBD7968730C , RUST_94FE2EBD7968730C , REFERENCE_94FE2EBD7968730C , NATIVE_1E2E2A4DD1A35FFC , RUST_1E2E2A4DD1A35FFC , REFERENCE_1E2E2A4DD1A35FFC , NATIVE_A0EF78A7C3F5E135 , RUST_A0EF78A7C3F5E135 , REFERENCE_A0EF78A7C3F5E135 , NATIVE_E04CD90C926F7EA3 , RUST_E04CD90C926F7EA3 , REFERENCE_E04CD90C926F7EA3 , NATIVE_D96ABD80B244E056 , RUST_D96ABD80B244E056 , REFERENCE_D96ABD80B244E056 , RUST_98DE19DB21AFDCAA , REFERENCE_98DE19DB21AFDCAA , RUST_4A65EBF039032AD8 , REFERENCE_4A65EBF039032AD8 , RUST_FB6E392F3155EA8C , REFERENCE_FB6E392F3155EA8C , RUST_DA30F26A52A7E86B , REFERENCE_DA30F26A52A7E86B , RUST_6F917196EB05A86F , REFERENCE_6F917196EB05A86F , RUST_362F20BF57AC3C55 , REFERENCE_362F20BF57AC3C55 , RUST_8ED062DA99646404 , REFERENCE_8ED062DA99646404 , RUST_60A000F3CCF268B9 , REFERENCE_60A000F3CCF268B9 , RUST_41BE4E3903922854 , REFERENCE_41BE4E3903922854 , RUST_546DEAD507681B48 , REFERENCE_546DEAD507681B48 , RUST_54B99414D51AA5D2 , REFERENCE_54B99414D51AA5D2 , RUST_A3B7417CB72853C0 , REFERENCE_A3B7417CB72853C0 , RUST_E9D4420B77A070AB , REFERENCE_E9D4420B77A070AB , RUST_EF1D02C0CBBE5939 , REFERENCE_EF1D02C0CBBE5939 , RUST_255CB16BFD9764C4 , REFERENCE_255CB16BFD9764C4 , RUST_16086248FDAC209E , REFERENCE_16086248FDAC209E , RUST_16357A720BAC8417 , REFERENCE_16357A720BAC8417 , RUST_20167EC236D16752 , REFERENCE_20167EC236D16752 , RUST_E5E220A33CB6537B , REFERENCE_E5E220A33CB6537B , RUST_426788FCB4FAFF58 , REFERENCE_426788FCB4FAFF58 , RUST_426D51B9053FD76E , REFERENCE_426D51B9053FD76E , RUST_5D0116C46FC9A082 , REFERENCE_5D0116C46FC9A082 , RUST_75E9A1293D539DDB , REFERENCE_75E9A1293D539DDB , RUST_E675940406205553 , REFERENCE_E675940406205553] , } , } ,);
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
