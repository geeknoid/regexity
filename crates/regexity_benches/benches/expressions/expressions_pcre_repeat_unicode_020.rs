//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_020";
regexity::regex!(Native0, "rel=[\"'][^\"']*wp-att-(\\d+)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "rel=[\"'][^\"']*wp-att-(\\d+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "CFNetwork/1[01].{0,100} Darwin/19\\.\\d+",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "CFNetwork/1[01].{0,100} Darwin/19\\.\\d+",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, " [\\$\\@%] \\S+ ", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, " [\\$\\@%] \\S+ ", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "Play[Bb]ook.{1,200}RIM Tablet OS", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "Play[Bb]ook.{1,200}RIM Tablet OS", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "AppPath=[C-Z]:\\\\\\\\[^\\\\]{1,64}\\.exe",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "AppPath=[C-Z]:\\\\\\\\[^\\\\]{1,64}\\.exe",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "Results written to \\[[C-Z]:\\\\Program Files\\\\Commvault\\\\ContentStore\\\\Apache\\\\webapps\\\\ROOT\\\\[^\\\\]{1,20}\\.jsp\\]",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "Results written to \\[[C-Z]:\\\\Program Files\\\\Commvault\\\\ContentStore\\\\Apache\\\\webapps\\\\ROOT\\\\[^\\\\]{1,20}\\.jsp\\]",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "Updated from upstream on .+?\\.", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "Updated from upstream on .+?\\.", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\/\\*[^\\*]+?\\*\\/", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\/\\*[^\\*]+?\\*\\/", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "<img.+?src=['\"]cid:([^'\"]+)['\"].*?>",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "<img.+?src=['\"]cid:([^'\"]+)['\"].*?>",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "CREATE TABLE sqlite_.+?\\);[\\r\\n]+",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "CREATE TABLE sqlite_.+?\\);[\\r\\n]+",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "Build/(?:[Cc]elkon)+_?([^;/_\\)]+)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "Build/(?:[Cc]elkon)+_?([^;/_\\)]+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "HTTP/[0-9\\.]+\\s+([0-9]+)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "HTTP/[0-9\\.]+\\s+([0-9]+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "Violation of [A-Z ]+ constraint '([^']+)'",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "Violation of [A-Z ]+ constraint '([^']+)'",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "https://twitter\\.com/[a-zA-Z0-9]+/timelines/\\d+",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "https://twitter\\.com/[a-zA-Z0-9]+/timelines/\\d+",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "sub\\s+([A-Za-z]\\w*)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "sub\\s+([A-Za-z]\\w*)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "Signed-off-by:\\s+(.*\\S)\\s*\\n", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "Signed-off-by:\\s+(.*\\S)\\s*\\n", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "From:\\s+(.*\\S)\\s*\\n", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "From:\\s+(.*\\S)\\s*\\n", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "wshfile:[^\\x22\\x27\\s]+(\\\\|\\/)\\.\\.(\\\\|\\/)[^\\x22\\x27\\s]+\\.vbs",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "wshfile:[^\\x22\\x27\\s]+(\\\\|\\/)\\.\\.(\\\\|\\/)[^\\x22\\x27\\s]+\\.vbs",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "query time:\\s+([0-9.]+)\\smsec.*",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "query time:\\s+([0-9.]+)\\smsec.*", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "Date:\\s+([^\\n]+)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "Date:\\s+([^\\n]+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "PERL_SUBVERSION\\s+(\\d+)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "PERL_SUBVERSION\\s+(\\d+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "@see\\s+(\\S+)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "@see\\s+(\\S+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "PERL_REVISION\\s+(\\d+)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "PERL_REVISION\\s+(\\d+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "Most likely cleavage site between pos\\.\\s+(\\d+)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "Most likely cleavage site between pos\\.\\s+(\\d+)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "PERL_VERSION\\s+(\\d+)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "PERL_VERSION\\s+(\\d+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "open\\s+(\\w+)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "open\\s+(\\w+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "Name:\\s+(\\S+)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "Name:\\s+(\\S+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "Supporting\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "Supporting\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "MemTotal:[\\s\\t]+([\\d]+)\\s+kB", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "MemTotal:[\\s\\t]+([\\d]+)\\s+kB", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "MemFree:[\\s\\t]+([\\d]+)\\s+kB", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "MemFree:[\\s\\t]+([\\d]+)\\s+kB", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\!Format\\s+([^\\;]+)\\s*", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\!Format\\s+([^\\;]+)\\s*", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "USING\\s+(\\w+)\\s*\\((.*)\\)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "USING\\s+(\\w+)\\s*\\((.*)\\)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13698usize,
        id: "1f8cfdfb954e670f",
        pattern: "rel=[\"'][^\"']*wp-att-(\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/post.php",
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
        index: 4710usize,
        id: "eac051a279df131b",
        pattern: "CFNetwork/1[01].{0,100} Darwin/19\\.\\d+",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 160usize,
        id: "ae8fb79b55221d10",
        pattern: " [\\$\\@%] \\S+ ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Variables/ProhibitEvilVariables.pm",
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
        index: 5080usize,
        id: "0c43d40a11b595a1",
        pattern: "Play[Bb]ook.{1,200}RIM Tablet OS",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4626usize,
        id: "51f42333e88ae1ed",
        pattern: "AppPath=[C-Z]:\\\\\\\\[^\\\\]{1,64}\\.exe",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_susp_wer_files.yar",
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
        index: 5120usize,
        id: "f87ac434a6723bec",
        pattern: "Results written to \\[[C-Z]:\\\\Program Files\\\\Commvault\\\\ContentStore\\\\Apache\\\\webapps\\\\ROOT\\\\[^\\\\]{1,20}\\.jsp\\]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_commvault_cve_2025_57791.yar",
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
        index: 5219usize,
        id: "5fa0400d12d127fc",
        pattern: "Updated from upstream on .+?\\.",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Mime/Resources/bin/update_mime_types.php",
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
        index: 6854usize,
        id: "cab42a2efb1a34b1",
        pattern: "\\/\\*[^\\*]+?\\*\\/",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/Component/ACLComponent.php",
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
        index: 4401usize,
        id: "61d27cd63d9b708b",
        pattern: "<img.+?src=['\"]cid:([^'\"]+)['\"].*?>",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Mail/Mailer.php",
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
        index: 4750usize,
        id: "5140529547eb1d91",
        pattern: "CREATE TABLE sqlite_.+?\\);[\\r\\n]+",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/Schema/SqliteSchemaState.php",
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
        index: 4668usize,
        id: "717a25589fee17a2",
        pattern: "Build/(?:[Cc]elkon)+_?([^;/_\\)]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4877usize,
        id: "64fdbedfbb8b26a9",
        pattern: "HTTP/[0-9\\.]+\\s+([0-9]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Utils/HttpRequest.php",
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
        index: 5234usize,
        id: "49fa699fb65c16fc",
        pattern: "Violation of [A-Z ]+ constraint '([^']+)'",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/SqlServerConnection.php",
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
        index: 13407usize,
        id: "89b3524606daeead",
        pattern: "https://twitter\\.com/[a-zA-Z0-9]+/timelines/\\d+",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/twitter_timeline_tag.rb",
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
        index: 13779usize,
        id: "e7e6ef4c9276cdbb",
        pattern: "sub\\s+([A-Za-z]\\w*)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/utils/pl2pm.PL",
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
        index: 5164usize,
        id: "880d3d18276299c8",
        pattern: "Signed-off-by:\\s+(.*\\S)\\s*\\n",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN.pm",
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
        index: 4847usize,
        id: "abb063c0ea892fe0",
        pattern: "From:\\s+(.*\\S)\\s*\\n",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN.pm",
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
        index: 13919usize,
        id: "6615693aa8095846",
        pattern: "wshfile:[^\\x22\\x27\\s]+(\\\\|\\/)\\.\\.(\\\\|\\/)[^\\x22\\x27\\s]+\\.vbs",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2018-8495/cve-2018-8495.rules",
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
        index: 13679usize,
        id: "71e39376d79c51ed",
        pattern: "query time:\\s+([0-9.]+)\\smsec.*",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/DNS.pm",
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
        index: 4801usize,
        id: "33ef2a3cb0c6b5b7",
        pattern: "Date:\\s+([^\\n]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_output_html.php",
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
        index: 5051usize,
        id: "429563273f849549",
        pattern: "PERL_SUBVERSION\\s+(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/Porting/makerel",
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
        index: 4578usize,
        id: "4ec49b8e2e2304a1",
        pattern: "@see\\s+(\\S+)",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/PHPStan/Rules/CodeCoverageIgnore/ExemptionResolver.php",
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
        index: 5050usize,
        id: "6ca85099eada7eaa",
        pattern: "PERL_REVISION\\s+(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/Porting/makerel",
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
        index: 4985usize,
        id: "7acbc9bb24a03f53",
        pattern: "Most likely cleavage site between pos\\.\\s+(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Signalp.pm",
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
        index: 5052usize,
        id: "98a9125da69af679",
        pattern: "PERL_VERSION\\s+(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/Porting/makerel",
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
        index: 13611usize,
        id: "9a851498878233ce",
        pattern: "open\\s+(\\w+)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/utils/pl2pm.PL",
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
        index: 5019usize,
        id: "a2b01115624fb23b",
        pattern: "Name:\\s+(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/msf.pm",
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
        index: 5179usize,
        id: "a95d7e524dbecd20",
        pattern: "Supporting\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Genewise.pm",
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
        index: 4968usize,
        id: "038781e8781fc505",
        pattern: "MemTotal:[\\s\\t]+([\\d]+)\\s+kB",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Dashboard/MispSystemResourceWidget.php",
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
        index: 4967usize,
        id: "395c526123d7ae61",
        pattern: "MemFree:[\\s\\t]+([\\d]+)\\s+kB",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Dashboard/MispSystemResourceWidget.php",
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
        index: 6225usize,
        id: "8776af4ddaee7017",
        pattern: "\\!Format\\s+([^\\;]+)\\s*",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/mega.pm",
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
        index: 5207usize,
        id: "f9570e5ba14134a5",
        pattern: "USING\\s+(\\w+)\\s*\\((.*)\\)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/sqlite3_adapter.rb",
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
    fn setup_native_1f8cfdfb954e670f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F8CFDFB954E670F,
        GROUP_NAME,
        "count_pcre_rel_wp_att_d_1f8cfdfb954e670f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f8cfdfb954e670f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f8cfdfb954e670f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f8cfdfb954e670f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f8cfdfb954e670f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f8cfdfb954e670f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f8cfdfb954e670f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f8cfdfb954e670f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f8cfdfb954e670f)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f8cfdfb954e670f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f8cfdfb954e670f)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f8cfdfb954e670f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f8cfdfb954e670f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f8cfdfb954e670f)]
    fn native_1f8cfdfb954e670f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f8cfdfb954e670f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f8cfdfb954e670f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F8CFDFB954E670F,
        GROUP_NAME,
        "count_rust_rel_wp_att_d_1f8cfdfb954e670f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f8cfdfb954e670f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f8cfdfb954e670f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f8cfdfb954e670f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f8cfdfb954e670f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f8cfdfb954e670f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f8cfdfb954e670f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f8cfdfb954e670f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f8cfdfb954e670f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f8cfdfb954e670f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f8cfdfb954e670f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f8cfdfb954e670f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f8cfdfb954e670f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f8cfdfb954e670f)]
    fn rust_1f8cfdfb954e670f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f8cfdfb954e670f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f8cfdfb954e670f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F8CFDFB954E670F,
        GROUP_NAME,
        "count_rust_rel_wp_att_d_1f8cfdfb954e670f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f8cfdfb954e670f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f8cfdfb954e670f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f8cfdfb954e670f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f8cfdfb954e670f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f8cfdfb954e670f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f8cfdfb954e670f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f8cfdfb954e670f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f8cfdfb954e670f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f8cfdfb954e670f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f8cfdfb954e670f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f8cfdfb954e670f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f8cfdfb954e670f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f8cfdfb954e670f)]
    fn reference_1f8cfdfb954e670f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f8cfdfb954e670f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eac051a279df131b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAC051A279DF131B,
        GROUP_NAME,
        "count_rust_cfnetwork_1_01_0_eac051a279df131b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eac051a279df131b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eac051a279df131b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eac051a279df131b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eac051a279df131b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eac051a279df131b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eac051a279df131b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eac051a279df131b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eac051a279df131b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eac051a279df131b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eac051a279df131b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eac051a279df131b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eac051a279df131b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eac051a279df131b)]
    fn rust_eac051a279df131b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eac051a279df131b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eac051a279df131b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAC051A279DF131B,
        GROUP_NAME,
        "count_rust_cfnetwork_1_01_0_eac051a279df131b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eac051a279df131b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eac051a279df131b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eac051a279df131b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eac051a279df131b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eac051a279df131b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eac051a279df131b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eac051a279df131b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eac051a279df131b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eac051a279df131b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eac051a279df131b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eac051a279df131b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eac051a279df131b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eac051a279df131b)]
    fn reference_eac051a279df131b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eac051a279df131b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae8fb79b55221d10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AE8FB79B55221D10, GROUP_NAME, "count_rust_s_ae8fb79b55221d10")]
    #[bench::empty(args = (0usize), setup = setup_rust_ae8fb79b55221d10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae8fb79b55221d10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae8fb79b55221d10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae8fb79b55221d10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae8fb79b55221d10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae8fb79b55221d10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae8fb79b55221d10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae8fb79b55221d10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae8fb79b55221d10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae8fb79b55221d10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae8fb79b55221d10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae8fb79b55221d10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae8fb79b55221d10)]
    fn rust_ae8fb79b55221d10(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae8fb79b55221d10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae8fb79b55221d10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE8FB79B55221D10,
        GROUP_NAME,
        "count_rust_s_ae8fb79b55221d10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae8fb79b55221d10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae8fb79b55221d10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae8fb79b55221d10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae8fb79b55221d10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae8fb79b55221d10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae8fb79b55221d10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae8fb79b55221d10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae8fb79b55221d10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae8fb79b55221d10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae8fb79b55221d10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae8fb79b55221d10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae8fb79b55221d10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae8fb79b55221d10)]
    fn reference_ae8fb79b55221d10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae8fb79b55221d10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c43d40a11b595a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C43D40A11B595A1,
        GROUP_NAME,
        "count_rust_play_bb_ook_1_0c43d40a11b595a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c43d40a11b595a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c43d40a11b595a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c43d40a11b595a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c43d40a11b595a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c43d40a11b595a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c43d40a11b595a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c43d40a11b595a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c43d40a11b595a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c43d40a11b595a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c43d40a11b595a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c43d40a11b595a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c43d40a11b595a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c43d40a11b595a1)]
    fn rust_0c43d40a11b595a1(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c43d40a11b595a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c43d40a11b595a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C43D40A11B595A1,
        GROUP_NAME,
        "count_rust_play_bb_ook_1_0c43d40a11b595a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c43d40a11b595a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c43d40a11b595a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c43d40a11b595a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c43d40a11b595a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c43d40a11b595a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c43d40a11b595a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c43d40a11b595a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c43d40a11b595a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c43d40a11b595a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c43d40a11b595a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c43d40a11b595a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c43d40a11b595a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c43d40a11b595a1)]
    fn reference_0c43d40a11b595a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c43d40a11b595a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51f42333e88ae1ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51F42333E88AE1ED,
        GROUP_NAME,
        "count_rust_apppath_c_z_1_51f42333e88ae1ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51f42333e88ae1ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51f42333e88ae1ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51f42333e88ae1ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51f42333e88ae1ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51f42333e88ae1ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51f42333e88ae1ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51f42333e88ae1ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51f42333e88ae1ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51f42333e88ae1ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51f42333e88ae1ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51f42333e88ae1ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51f42333e88ae1ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51f42333e88ae1ed)]
    fn rust_51f42333e88ae1ed(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51f42333e88ae1ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51f42333e88ae1ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51F42333E88AE1ED,
        GROUP_NAME,
        "count_rust_apppath_c_z_1_51f42333e88ae1ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51f42333e88ae1ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51f42333e88ae1ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51f42333e88ae1ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51f42333e88ae1ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51f42333e88ae1ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51f42333e88ae1ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51f42333e88ae1ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51f42333e88ae1ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51f42333e88ae1ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51f42333e88ae1ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51f42333e88ae1ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51f42333e88ae1ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51f42333e88ae1ed)]
    fn reference_51f42333e88ae1ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51f42333e88ae1ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f87ac434a6723bec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F87AC434A6723BEC,
        GROUP_NAME,
        "count_rust_results_written_to_c_f87ac434a6723bec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f87ac434a6723bec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f87ac434a6723bec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f87ac434a6723bec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f87ac434a6723bec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f87ac434a6723bec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f87ac434a6723bec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f87ac434a6723bec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f87ac434a6723bec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f87ac434a6723bec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f87ac434a6723bec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f87ac434a6723bec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f87ac434a6723bec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f87ac434a6723bec)]
    fn rust_f87ac434a6723bec(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f87ac434a6723bec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f87ac434a6723bec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F87AC434A6723BEC,
        GROUP_NAME,
        "count_rust_results_written_to_c_f87ac434a6723bec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f87ac434a6723bec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f87ac434a6723bec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f87ac434a6723bec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f87ac434a6723bec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f87ac434a6723bec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f87ac434a6723bec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f87ac434a6723bec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f87ac434a6723bec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f87ac434a6723bec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f87ac434a6723bec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f87ac434a6723bec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f87ac434a6723bec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f87ac434a6723bec)]
    fn reference_f87ac434a6723bec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f87ac434a6723bec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5fa0400d12d127fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5FA0400D12D127FC,
        GROUP_NAME,
        "count_rust_updated_from_upstream_on_5fa0400d12d127fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5fa0400d12d127fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5fa0400d12d127fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5fa0400d12d127fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5fa0400d12d127fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5fa0400d12d127fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5fa0400d12d127fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5fa0400d12d127fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5fa0400d12d127fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5fa0400d12d127fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5fa0400d12d127fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5fa0400d12d127fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5fa0400d12d127fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5fa0400d12d127fc)]
    fn rust_5fa0400d12d127fc(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5fa0400d12d127fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5fa0400d12d127fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FA0400D12D127FC,
        GROUP_NAME,
        "count_rust_updated_from_upstream_on_5fa0400d12d127fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5fa0400d12d127fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5fa0400d12d127fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5fa0400d12d127fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5fa0400d12d127fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5fa0400d12d127fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5fa0400d12d127fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5fa0400d12d127fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5fa0400d12d127fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5fa0400d12d127fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5fa0400d12d127fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5fa0400d12d127fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5fa0400d12d127fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5fa0400d12d127fc)]
    fn reference_5fa0400d12d127fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5fa0400d12d127fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cab42a2efb1a34b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAB42A2EFB1A34B1,
        GROUP_NAME,
        "count_rust_pattern_cab42a2efb1a34b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cab42a2efb1a34b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cab42a2efb1a34b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cab42a2efb1a34b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cab42a2efb1a34b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cab42a2efb1a34b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cab42a2efb1a34b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cab42a2efb1a34b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cab42a2efb1a34b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cab42a2efb1a34b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cab42a2efb1a34b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cab42a2efb1a34b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cab42a2efb1a34b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cab42a2efb1a34b1)]
    fn rust_cab42a2efb1a34b1(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cab42a2efb1a34b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cab42a2efb1a34b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAB42A2EFB1A34B1,
        GROUP_NAME,
        "count_rust_pattern_cab42a2efb1a34b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cab42a2efb1a34b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cab42a2efb1a34b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cab42a2efb1a34b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cab42a2efb1a34b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cab42a2efb1a34b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cab42a2efb1a34b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cab42a2efb1a34b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cab42a2efb1a34b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cab42a2efb1a34b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cab42a2efb1a34b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cab42a2efb1a34b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cab42a2efb1a34b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cab42a2efb1a34b1)]
    fn reference_cab42a2efb1a34b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cab42a2efb1a34b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_61d27cd63d9b708b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_61D27CD63D9B708B,
        GROUP_NAME,
        "count_pcre_img_src_cid_61d27cd63d9b708b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_61d27cd63d9b708b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_61d27cd63d9b708b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_61d27cd63d9b708b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_61d27cd63d9b708b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_61d27cd63d9b708b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_61d27cd63d9b708b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_61d27cd63d9b708b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_61d27cd63d9b708b)]
    #[bench::space_run(args = (8usize), setup = setup_native_61d27cd63d9b708b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_61d27cd63d9b708b)]
    #[bench::alternating(args = (10usize), setup = setup_native_61d27cd63d9b708b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_61d27cd63d9b708b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_61d27cd63d9b708b)]
    fn native_61d27cd63d9b708b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_61d27cd63d9b708b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61d27cd63d9b708b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61D27CD63D9B708B,
        GROUP_NAME,
        "count_rust_img_src_cid_61d27cd63d9b708b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61d27cd63d9b708b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61d27cd63d9b708b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61d27cd63d9b708b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61d27cd63d9b708b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61d27cd63d9b708b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61d27cd63d9b708b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61d27cd63d9b708b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61d27cd63d9b708b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61d27cd63d9b708b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61d27cd63d9b708b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61d27cd63d9b708b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61d27cd63d9b708b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61d27cd63d9b708b)]
    fn rust_61d27cd63d9b708b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61d27cd63d9b708b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61d27cd63d9b708b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61D27CD63D9B708B,
        GROUP_NAME,
        "count_rust_img_src_cid_61d27cd63d9b708b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61d27cd63d9b708b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61d27cd63d9b708b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61d27cd63d9b708b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61d27cd63d9b708b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61d27cd63d9b708b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61d27cd63d9b708b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61d27cd63d9b708b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61d27cd63d9b708b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61d27cd63d9b708b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61d27cd63d9b708b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61d27cd63d9b708b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61d27cd63d9b708b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61d27cd63d9b708b)]
    fn reference_61d27cd63d9b708b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61d27cd63d9b708b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5140529547eb1d91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5140529547EB1D91,
        GROUP_NAME,
        "count_rust_create_table_sqlite_r_5140529547eb1d91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5140529547eb1d91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5140529547eb1d91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5140529547eb1d91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5140529547eb1d91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5140529547eb1d91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5140529547eb1d91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5140529547eb1d91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5140529547eb1d91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5140529547eb1d91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5140529547eb1d91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5140529547eb1d91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5140529547eb1d91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5140529547eb1d91)]
    fn rust_5140529547eb1d91(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5140529547eb1d91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5140529547eb1d91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5140529547EB1D91,
        GROUP_NAME,
        "count_rust_create_table_sqlite_r_5140529547eb1d91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5140529547eb1d91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5140529547eb1d91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5140529547eb1d91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5140529547eb1d91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5140529547eb1d91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5140529547eb1d91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5140529547eb1d91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5140529547eb1d91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5140529547eb1d91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5140529547eb1d91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5140529547eb1d91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5140529547eb1d91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5140529547eb1d91)]
    fn reference_5140529547eb1d91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5140529547eb1d91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_717a25589fee17a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_717A25589FEE17A2,
        GROUP_NAME,
        "count_rust_build_cc_elkon_717a25589fee17a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_717a25589fee17a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_717a25589fee17a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_717a25589fee17a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_717a25589fee17a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_717a25589fee17a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_717a25589fee17a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_717a25589fee17a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_717a25589fee17a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_717a25589fee17a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_717a25589fee17a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_717a25589fee17a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_717a25589fee17a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_717a25589fee17a2)]
    fn rust_717a25589fee17a2(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_717a25589fee17a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_717a25589fee17a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_717A25589FEE17A2,
        GROUP_NAME,
        "count_rust_build_cc_elkon_717a25589fee17a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_717a25589fee17a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_717a25589fee17a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_717a25589fee17a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_717a25589fee17a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_717a25589fee17a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_717a25589fee17a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_717a25589fee17a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_717a25589fee17a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_717a25589fee17a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_717a25589fee17a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_717a25589fee17a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_717a25589fee17a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_717a25589fee17a2)]
    fn reference_717a25589fee17a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_717a25589fee17a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64fdbedfbb8b26a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64FDBEDFBB8B26A9,
        GROUP_NAME,
        "count_rust_http_0_9_s_64fdbedfbb8b26a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64fdbedfbb8b26a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64fdbedfbb8b26a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64fdbedfbb8b26a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64fdbedfbb8b26a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64fdbedfbb8b26a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64fdbedfbb8b26a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64fdbedfbb8b26a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64fdbedfbb8b26a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64fdbedfbb8b26a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64fdbedfbb8b26a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64fdbedfbb8b26a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64fdbedfbb8b26a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64fdbedfbb8b26a9)]
    fn rust_64fdbedfbb8b26a9(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64fdbedfbb8b26a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64fdbedfbb8b26a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64FDBEDFBB8B26A9,
        GROUP_NAME,
        "count_rust_http_0_9_s_64fdbedfbb8b26a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64fdbedfbb8b26a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64fdbedfbb8b26a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64fdbedfbb8b26a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64fdbedfbb8b26a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64fdbedfbb8b26a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64fdbedfbb8b26a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64fdbedfbb8b26a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64fdbedfbb8b26a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64fdbedfbb8b26a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64fdbedfbb8b26a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64fdbedfbb8b26a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64fdbedfbb8b26a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64fdbedfbb8b26a9)]
    fn reference_64fdbedfbb8b26a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64fdbedfbb8b26a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49fa699fb65c16fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49FA699FB65C16FC,
        GROUP_NAME,
        "count_rust_violation_of_a_z_49fa699fb65c16fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49fa699fb65c16fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49fa699fb65c16fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49fa699fb65c16fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49fa699fb65c16fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49fa699fb65c16fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49fa699fb65c16fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49fa699fb65c16fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49fa699fb65c16fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49fa699fb65c16fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49fa699fb65c16fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49fa699fb65c16fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49fa699fb65c16fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49fa699fb65c16fc)]
    fn rust_49fa699fb65c16fc(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49fa699fb65c16fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49fa699fb65c16fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49FA699FB65C16FC,
        GROUP_NAME,
        "count_rust_violation_of_a_z_49fa699fb65c16fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49fa699fb65c16fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49fa699fb65c16fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49fa699fb65c16fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49fa699fb65c16fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49fa699fb65c16fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49fa699fb65c16fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49fa699fb65c16fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49fa699fb65c16fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49fa699fb65c16fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49fa699fb65c16fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49fa699fb65c16fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49fa699fb65c16fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49fa699fb65c16fc)]
    fn reference_49fa699fb65c16fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49fa699fb65c16fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89b3524606daeead(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89B3524606DAEEAD,
        GROUP_NAME,
        "count_rust_https_twitter_com_a_89b3524606daeead"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89b3524606daeead)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89b3524606daeead)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89b3524606daeead)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89b3524606daeead)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89b3524606daeead)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89b3524606daeead)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89b3524606daeead)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89b3524606daeead)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89b3524606daeead)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89b3524606daeead)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89b3524606daeead)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89b3524606daeead)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89b3524606daeead)]
    fn rust_89b3524606daeead(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89b3524606daeead"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89b3524606daeead(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89B3524606DAEEAD,
        GROUP_NAME,
        "count_rust_https_twitter_com_a_89b3524606daeead"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89b3524606daeead)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89b3524606daeead)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89b3524606daeead)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89b3524606daeead)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89b3524606daeead)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89b3524606daeead)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89b3524606daeead)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89b3524606daeead)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89b3524606daeead)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89b3524606daeead)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89b3524606daeead)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89b3524606daeead)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89b3524606daeead)]
    fn reference_89b3524606daeead(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89b3524606daeead"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e7e6ef4c9276cdbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E7E6EF4C9276CDBB,
        GROUP_NAME,
        "count_pcre_sub_s_a_za_e7e6ef4c9276cdbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e7e6ef4c9276cdbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e7e6ef4c9276cdbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e7e6ef4c9276cdbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e7e6ef4c9276cdbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e7e6ef4c9276cdbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e7e6ef4c9276cdbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e7e6ef4c9276cdbb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e7e6ef4c9276cdbb)]
    #[bench::space_run(args = (8usize), setup = setup_native_e7e6ef4c9276cdbb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e7e6ef4c9276cdbb)]
    #[bench::alternating(args = (10usize), setup = setup_native_e7e6ef4c9276cdbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e7e6ef4c9276cdbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e7e6ef4c9276cdbb)]
    fn native_e7e6ef4c9276cdbb(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e7e6ef4c9276cdbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7e6ef4c9276cdbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7E6EF4C9276CDBB,
        GROUP_NAME,
        "count_rust_sub_s_a_za_e7e6ef4c9276cdbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7e6ef4c9276cdbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7e6ef4c9276cdbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7e6ef4c9276cdbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7e6ef4c9276cdbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7e6ef4c9276cdbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7e6ef4c9276cdbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7e6ef4c9276cdbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7e6ef4c9276cdbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7e6ef4c9276cdbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7e6ef4c9276cdbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7e6ef4c9276cdbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7e6ef4c9276cdbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7e6ef4c9276cdbb)]
    fn rust_e7e6ef4c9276cdbb(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7e6ef4c9276cdbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7e6ef4c9276cdbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7E6EF4C9276CDBB,
        GROUP_NAME,
        "count_rust_sub_s_a_za_e7e6ef4c9276cdbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7e6ef4c9276cdbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7e6ef4c9276cdbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7e6ef4c9276cdbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7e6ef4c9276cdbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7e6ef4c9276cdbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7e6ef4c9276cdbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7e6ef4c9276cdbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7e6ef4c9276cdbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7e6ef4c9276cdbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7e6ef4c9276cdbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7e6ef4c9276cdbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7e6ef4c9276cdbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7e6ef4c9276cdbb)]
    fn reference_e7e6ef4c9276cdbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7e6ef4c9276cdbb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_880d3d18276299c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_880D3D18276299C8,
        GROUP_NAME,
        "count_pcre_signed_off_by_s_880d3d18276299c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_880d3d18276299c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_880d3d18276299c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_880d3d18276299c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_880d3d18276299c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_880d3d18276299c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_880d3d18276299c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_880d3d18276299c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_880d3d18276299c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_880d3d18276299c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_880d3d18276299c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_880d3d18276299c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_880d3d18276299c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_880d3d18276299c8)]
    fn native_880d3d18276299c8(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_880d3d18276299c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_880d3d18276299c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_880D3D18276299C8,
        GROUP_NAME,
        "count_rust_signed_off_by_s_880d3d18276299c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_880d3d18276299c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_880d3d18276299c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_880d3d18276299c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_880d3d18276299c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_880d3d18276299c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_880d3d18276299c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_880d3d18276299c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_880d3d18276299c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_880d3d18276299c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_880d3d18276299c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_880d3d18276299c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_880d3d18276299c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_880d3d18276299c8)]
    fn rust_880d3d18276299c8(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_880d3d18276299c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_880d3d18276299c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_880D3D18276299C8,
        GROUP_NAME,
        "count_rust_signed_off_by_s_880d3d18276299c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_880d3d18276299c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_880d3d18276299c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_880d3d18276299c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_880d3d18276299c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_880d3d18276299c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_880d3d18276299c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_880d3d18276299c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_880d3d18276299c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_880d3d18276299c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_880d3d18276299c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_880d3d18276299c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_880d3d18276299c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_880d3d18276299c8)]
    fn reference_880d3d18276299c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_880d3d18276299c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_abb063c0ea892fe0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ABB063C0EA892FE0,
        GROUP_NAME,
        "count_pcre_from_s_s_s_abb063c0ea892fe0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_abb063c0ea892fe0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_abb063c0ea892fe0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_abb063c0ea892fe0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_abb063c0ea892fe0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_abb063c0ea892fe0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_abb063c0ea892fe0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_abb063c0ea892fe0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_abb063c0ea892fe0)]
    #[bench::space_run(args = (8usize), setup = setup_native_abb063c0ea892fe0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_abb063c0ea892fe0)]
    #[bench::alternating(args = (10usize), setup = setup_native_abb063c0ea892fe0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_abb063c0ea892fe0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_abb063c0ea892fe0)]
    fn native_abb063c0ea892fe0(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_abb063c0ea892fe0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abb063c0ea892fe0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABB063C0EA892FE0,
        GROUP_NAME,
        "count_rust_from_s_s_s_abb063c0ea892fe0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_abb063c0ea892fe0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abb063c0ea892fe0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abb063c0ea892fe0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abb063c0ea892fe0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abb063c0ea892fe0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abb063c0ea892fe0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abb063c0ea892fe0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abb063c0ea892fe0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abb063c0ea892fe0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abb063c0ea892fe0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abb063c0ea892fe0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abb063c0ea892fe0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abb063c0ea892fe0)]
    fn rust_abb063c0ea892fe0(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abb063c0ea892fe0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abb063c0ea892fe0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABB063C0EA892FE0,
        GROUP_NAME,
        "count_rust_from_s_s_s_abb063c0ea892fe0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abb063c0ea892fe0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abb063c0ea892fe0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abb063c0ea892fe0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abb063c0ea892fe0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abb063c0ea892fe0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abb063c0ea892fe0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abb063c0ea892fe0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abb063c0ea892fe0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abb063c0ea892fe0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abb063c0ea892fe0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abb063c0ea892fe0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abb063c0ea892fe0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abb063c0ea892fe0)]
    fn reference_abb063c0ea892fe0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abb063c0ea892fe0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6615693aa8095846(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6615693AA8095846,
        GROUP_NAME,
        "count_rust_wshfile_x22_x27_s_6615693aa8095846"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6615693aa8095846)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6615693aa8095846)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6615693aa8095846)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6615693aa8095846)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6615693aa8095846)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6615693aa8095846)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6615693aa8095846)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6615693aa8095846)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6615693aa8095846)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6615693aa8095846)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6615693aa8095846)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6615693aa8095846)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6615693aa8095846)]
    fn rust_6615693aa8095846(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6615693aa8095846"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6615693aa8095846(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6615693AA8095846,
        GROUP_NAME,
        "count_rust_wshfile_x22_x27_s_6615693aa8095846"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6615693aa8095846)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6615693aa8095846)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6615693aa8095846)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6615693aa8095846)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6615693aa8095846)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6615693aa8095846)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6615693aa8095846)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6615693aa8095846)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6615693aa8095846)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6615693aa8095846)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6615693aa8095846)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6615693aa8095846)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6615693aa8095846)]
    fn reference_6615693aa8095846(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6615693aa8095846"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71e39376d79c51ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71E39376D79C51ED,
        GROUP_NAME,
        "count_rust_query_time_s_0_71e39376d79c51ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71e39376d79c51ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71e39376d79c51ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71e39376d79c51ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71e39376d79c51ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71e39376d79c51ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71e39376d79c51ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71e39376d79c51ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71e39376d79c51ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71e39376d79c51ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71e39376d79c51ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71e39376d79c51ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71e39376d79c51ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71e39376d79c51ed)]
    fn rust_71e39376d79c51ed(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71e39376d79c51ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71e39376d79c51ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71E39376D79C51ED,
        GROUP_NAME,
        "count_rust_query_time_s_0_71e39376d79c51ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71e39376d79c51ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71e39376d79c51ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71e39376d79c51ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71e39376d79c51ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71e39376d79c51ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71e39376d79c51ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71e39376d79c51ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71e39376d79c51ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71e39376d79c51ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71e39376d79c51ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71e39376d79c51ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71e39376d79c51ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71e39376d79c51ed)]
    fn reference_71e39376d79c51ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71e39376d79c51ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33ef2a3cb0c6b5b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33EF2A3CB0C6B5B7,
        GROUP_NAME,
        "count_rust_date_s_n_33ef2a3cb0c6b5b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33ef2a3cb0c6b5b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33ef2a3cb0c6b5b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33ef2a3cb0c6b5b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33ef2a3cb0c6b5b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33ef2a3cb0c6b5b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33ef2a3cb0c6b5b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33ef2a3cb0c6b5b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33ef2a3cb0c6b5b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33ef2a3cb0c6b5b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33ef2a3cb0c6b5b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33ef2a3cb0c6b5b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33ef2a3cb0c6b5b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33ef2a3cb0c6b5b7)]
    fn rust_33ef2a3cb0c6b5b7(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33ef2a3cb0c6b5b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33ef2a3cb0c6b5b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33EF2A3CB0C6B5B7,
        GROUP_NAME,
        "count_rust_date_s_n_33ef2a3cb0c6b5b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33ef2a3cb0c6b5b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33ef2a3cb0c6b5b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33ef2a3cb0c6b5b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33ef2a3cb0c6b5b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33ef2a3cb0c6b5b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33ef2a3cb0c6b5b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33ef2a3cb0c6b5b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33ef2a3cb0c6b5b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33ef2a3cb0c6b5b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33ef2a3cb0c6b5b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33ef2a3cb0c6b5b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33ef2a3cb0c6b5b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33ef2a3cb0c6b5b7)]
    fn reference_33ef2a3cb0c6b5b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33ef2a3cb0c6b5b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_429563273f849549(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_429563273F849549,
        GROUP_NAME,
        "count_pcre_perl_subversion_s_d_429563273f849549"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_429563273f849549)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_429563273f849549)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_429563273f849549)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_429563273f849549)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_429563273f849549)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_429563273f849549)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_429563273f849549)]
    #[bench::zero_run(args = (7usize), setup = setup_native_429563273f849549)]
    #[bench::space_run(args = (8usize), setup = setup_native_429563273f849549)]
    #[bench::newline_run(args = (9usize), setup = setup_native_429563273f849549)]
    #[bench::alternating(args = (10usize), setup = setup_native_429563273f849549)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_429563273f849549)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_429563273f849549)]
    fn native_429563273f849549(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_429563273f849549"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_429563273f849549(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_429563273F849549,
        GROUP_NAME,
        "count_rust_perl_subversion_s_d_429563273f849549"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_429563273f849549)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_429563273f849549)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_429563273f849549)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_429563273f849549)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_429563273f849549)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_429563273f849549)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_429563273f849549)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_429563273f849549)]
    #[bench::space_run(args = (8usize), setup = setup_rust_429563273f849549)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_429563273f849549)]
    #[bench::alternating(args = (10usize), setup = setup_rust_429563273f849549)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_429563273f849549)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_429563273f849549)]
    fn rust_429563273f849549(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_429563273f849549"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_429563273f849549(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_429563273F849549,
        GROUP_NAME,
        "count_rust_perl_subversion_s_d_429563273f849549"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_429563273f849549)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_429563273f849549)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_429563273f849549)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_429563273f849549)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_429563273f849549)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_429563273f849549)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_429563273f849549)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_429563273f849549)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_429563273f849549)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_429563273f849549)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_429563273f849549)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_429563273f849549)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_429563273f849549)]
    fn reference_429563273f849549(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_429563273f849549"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ec49b8e2e2304a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4EC49B8E2E2304A1,
        GROUP_NAME,
        "count_rust_see_s_s_4ec49b8e2e2304a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ec49b8e2e2304a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ec49b8e2e2304a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ec49b8e2e2304a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ec49b8e2e2304a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ec49b8e2e2304a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ec49b8e2e2304a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ec49b8e2e2304a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ec49b8e2e2304a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ec49b8e2e2304a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ec49b8e2e2304a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ec49b8e2e2304a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ec49b8e2e2304a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ec49b8e2e2304a1)]
    fn rust_4ec49b8e2e2304a1(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ec49b8e2e2304a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ec49b8e2e2304a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4EC49B8E2E2304A1,
        GROUP_NAME,
        "count_rust_see_s_s_4ec49b8e2e2304a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ec49b8e2e2304a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ec49b8e2e2304a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ec49b8e2e2304a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ec49b8e2e2304a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ec49b8e2e2304a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ec49b8e2e2304a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ec49b8e2e2304a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ec49b8e2e2304a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ec49b8e2e2304a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ec49b8e2e2304a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ec49b8e2e2304a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ec49b8e2e2304a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ec49b8e2e2304a1)]
    fn reference_4ec49b8e2e2304a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ec49b8e2e2304a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ca85099eada7eaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6CA85099EADA7EAA,
        GROUP_NAME,
        "count_pcre_perl_revision_s_d_6ca85099eada7eaa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ca85099eada7eaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ca85099eada7eaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ca85099eada7eaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ca85099eada7eaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ca85099eada7eaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ca85099eada7eaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ca85099eada7eaa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ca85099eada7eaa)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ca85099eada7eaa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ca85099eada7eaa)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ca85099eada7eaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ca85099eada7eaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ca85099eada7eaa)]
    fn native_6ca85099eada7eaa(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ca85099eada7eaa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ca85099eada7eaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6CA85099EADA7EAA,
        GROUP_NAME,
        "count_rust_perl_revision_s_d_6ca85099eada7eaa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ca85099eada7eaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ca85099eada7eaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ca85099eada7eaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ca85099eada7eaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ca85099eada7eaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ca85099eada7eaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ca85099eada7eaa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ca85099eada7eaa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ca85099eada7eaa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ca85099eada7eaa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ca85099eada7eaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ca85099eada7eaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ca85099eada7eaa)]
    fn rust_6ca85099eada7eaa(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ca85099eada7eaa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ca85099eada7eaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CA85099EADA7EAA,
        GROUP_NAME,
        "count_rust_perl_revision_s_d_6ca85099eada7eaa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ca85099eada7eaa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ca85099eada7eaa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ca85099eada7eaa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ca85099eada7eaa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ca85099eada7eaa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ca85099eada7eaa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ca85099eada7eaa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ca85099eada7eaa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ca85099eada7eaa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ca85099eada7eaa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ca85099eada7eaa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ca85099eada7eaa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ca85099eada7eaa)]
    fn reference_6ca85099eada7eaa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ca85099eada7eaa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7acbc9bb24a03f53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7ACBC9BB24A03F53,
        GROUP_NAME,
        "count_pcre_most_likely_cleavage_site_7acbc9bb24a03f53"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7acbc9bb24a03f53)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7acbc9bb24a03f53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7acbc9bb24a03f53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7acbc9bb24a03f53)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7acbc9bb24a03f53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7acbc9bb24a03f53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7acbc9bb24a03f53)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7acbc9bb24a03f53)]
    #[bench::space_run(args = (8usize), setup = setup_native_7acbc9bb24a03f53)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7acbc9bb24a03f53)]
    #[bench::alternating(args = (10usize), setup = setup_native_7acbc9bb24a03f53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7acbc9bb24a03f53)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7acbc9bb24a03f53)]
    fn native_7acbc9bb24a03f53(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7acbc9bb24a03f53"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7acbc9bb24a03f53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7ACBC9BB24A03F53,
        GROUP_NAME,
        "count_rust_most_likely_cleavage_site_7acbc9bb24a03f53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7acbc9bb24a03f53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7acbc9bb24a03f53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7acbc9bb24a03f53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7acbc9bb24a03f53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7acbc9bb24a03f53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7acbc9bb24a03f53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7acbc9bb24a03f53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7acbc9bb24a03f53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7acbc9bb24a03f53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7acbc9bb24a03f53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7acbc9bb24a03f53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7acbc9bb24a03f53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7acbc9bb24a03f53)]
    fn rust_7acbc9bb24a03f53(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7acbc9bb24a03f53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7acbc9bb24a03f53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7ACBC9BB24A03F53,
        GROUP_NAME,
        "count_rust_most_likely_cleavage_site_7acbc9bb24a03f53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7acbc9bb24a03f53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7acbc9bb24a03f53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7acbc9bb24a03f53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7acbc9bb24a03f53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7acbc9bb24a03f53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7acbc9bb24a03f53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7acbc9bb24a03f53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7acbc9bb24a03f53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7acbc9bb24a03f53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7acbc9bb24a03f53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7acbc9bb24a03f53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7acbc9bb24a03f53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7acbc9bb24a03f53)]
    fn reference_7acbc9bb24a03f53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7acbc9bb24a03f53"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98a9125da69af679(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98A9125DA69AF679,
        GROUP_NAME,
        "count_pcre_perl_version_s_d_98a9125da69af679"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98a9125da69af679)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98a9125da69af679)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98a9125da69af679)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98a9125da69af679)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98a9125da69af679)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98a9125da69af679)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98a9125da69af679)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98a9125da69af679)]
    #[bench::space_run(args = (8usize), setup = setup_native_98a9125da69af679)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98a9125da69af679)]
    #[bench::alternating(args = (10usize), setup = setup_native_98a9125da69af679)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98a9125da69af679)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98a9125da69af679)]
    fn native_98a9125da69af679(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98a9125da69af679"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98a9125da69af679(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98A9125DA69AF679,
        GROUP_NAME,
        "count_rust_perl_version_s_d_98a9125da69af679"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98a9125da69af679)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98a9125da69af679)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98a9125da69af679)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98a9125da69af679)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98a9125da69af679)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98a9125da69af679)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98a9125da69af679)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98a9125da69af679)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98a9125da69af679)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98a9125da69af679)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98a9125da69af679)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98a9125da69af679)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98a9125da69af679)]
    fn rust_98a9125da69af679(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98a9125da69af679"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98a9125da69af679(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98A9125DA69AF679,
        GROUP_NAME,
        "count_rust_perl_version_s_d_98a9125da69af679"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98a9125da69af679)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98a9125da69af679)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98a9125da69af679)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98a9125da69af679)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98a9125da69af679)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98a9125da69af679)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98a9125da69af679)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98a9125da69af679)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98a9125da69af679)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98a9125da69af679)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98a9125da69af679)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98a9125da69af679)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98a9125da69af679)]
    fn reference_98a9125da69af679(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98a9125da69af679"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a851498878233ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A851498878233CE,
        GROUP_NAME,
        "count_pcre_open_s_w_9a851498878233ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a851498878233ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a851498878233ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a851498878233ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a851498878233ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a851498878233ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a851498878233ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a851498878233ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a851498878233ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a851498878233ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a851498878233ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a851498878233ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a851498878233ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a851498878233ce)]
    fn native_9a851498878233ce(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a851498878233ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a851498878233ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A851498878233CE,
        GROUP_NAME,
        "count_rust_open_s_w_9a851498878233ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a851498878233ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a851498878233ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a851498878233ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a851498878233ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a851498878233ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a851498878233ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a851498878233ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a851498878233ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a851498878233ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a851498878233ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a851498878233ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a851498878233ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a851498878233ce)]
    fn rust_9a851498878233ce(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a851498878233ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a851498878233ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A851498878233CE,
        GROUP_NAME,
        "count_rust_open_s_w_9a851498878233ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a851498878233ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a851498878233ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a851498878233ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a851498878233ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a851498878233ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a851498878233ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a851498878233ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a851498878233ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a851498878233ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a851498878233ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a851498878233ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a851498878233ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a851498878233ce)]
    fn reference_9a851498878233ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a851498878233ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2b01115624fb23b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2B01115624FB23B,
        GROUP_NAME,
        "count_rust_name_s_s_a2b01115624fb23b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2b01115624fb23b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2b01115624fb23b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2b01115624fb23b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2b01115624fb23b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2b01115624fb23b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2b01115624fb23b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2b01115624fb23b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2b01115624fb23b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2b01115624fb23b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2b01115624fb23b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2b01115624fb23b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2b01115624fb23b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2b01115624fb23b)]
    fn rust_a2b01115624fb23b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2b01115624fb23b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2b01115624fb23b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2B01115624FB23B,
        GROUP_NAME,
        "count_rust_name_s_s_a2b01115624fb23b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2b01115624fb23b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2b01115624fb23b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2b01115624fb23b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2b01115624fb23b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2b01115624fb23b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2b01115624fb23b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2b01115624fb23b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2b01115624fb23b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2b01115624fb23b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2b01115624fb23b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2b01115624fb23b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2b01115624fb23b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2b01115624fb23b)]
    fn reference_a2b01115624fb23b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2b01115624fb23b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a95d7e524dbecd20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A95D7E524DBECD20,
        GROUP_NAME,
        "count_pcre_supporting_s_d_s_a95d7e524dbecd20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a95d7e524dbecd20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a95d7e524dbecd20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a95d7e524dbecd20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a95d7e524dbecd20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a95d7e524dbecd20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a95d7e524dbecd20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a95d7e524dbecd20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a95d7e524dbecd20)]
    #[bench::space_run(args = (8usize), setup = setup_native_a95d7e524dbecd20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a95d7e524dbecd20)]
    #[bench::alternating(args = (10usize), setup = setup_native_a95d7e524dbecd20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a95d7e524dbecd20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a95d7e524dbecd20)]
    fn native_a95d7e524dbecd20(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a95d7e524dbecd20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a95d7e524dbecd20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A95D7E524DBECD20,
        GROUP_NAME,
        "count_rust_supporting_s_d_s_a95d7e524dbecd20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a95d7e524dbecd20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a95d7e524dbecd20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a95d7e524dbecd20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a95d7e524dbecd20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a95d7e524dbecd20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a95d7e524dbecd20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a95d7e524dbecd20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a95d7e524dbecd20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a95d7e524dbecd20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a95d7e524dbecd20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a95d7e524dbecd20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a95d7e524dbecd20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a95d7e524dbecd20)]
    fn rust_a95d7e524dbecd20(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a95d7e524dbecd20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a95d7e524dbecd20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A95D7E524DBECD20,
        GROUP_NAME,
        "count_rust_supporting_s_d_s_a95d7e524dbecd20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a95d7e524dbecd20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a95d7e524dbecd20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a95d7e524dbecd20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a95d7e524dbecd20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a95d7e524dbecd20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a95d7e524dbecd20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a95d7e524dbecd20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a95d7e524dbecd20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a95d7e524dbecd20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a95d7e524dbecd20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a95d7e524dbecd20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a95d7e524dbecd20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a95d7e524dbecd20)]
    fn reference_a95d7e524dbecd20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a95d7e524dbecd20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_038781e8781fc505(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_038781E8781FC505,
        GROUP_NAME,
        "count_pcre_memtotal_s_t_d_038781e8781fc505"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_038781e8781fc505)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_038781e8781fc505)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_038781e8781fc505)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_038781e8781fc505)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_038781e8781fc505)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_038781e8781fc505)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_038781e8781fc505)]
    #[bench::zero_run(args = (7usize), setup = setup_native_038781e8781fc505)]
    #[bench::space_run(args = (8usize), setup = setup_native_038781e8781fc505)]
    #[bench::newline_run(args = (9usize), setup = setup_native_038781e8781fc505)]
    #[bench::alternating(args = (10usize), setup = setup_native_038781e8781fc505)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_038781e8781fc505)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_038781e8781fc505)]
    fn native_038781e8781fc505(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_038781e8781fc505"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_038781e8781fc505(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_038781E8781FC505,
        GROUP_NAME,
        "count_rust_memtotal_s_t_d_038781e8781fc505"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_038781e8781fc505)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_038781e8781fc505)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_038781e8781fc505)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_038781e8781fc505)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_038781e8781fc505)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_038781e8781fc505)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_038781e8781fc505)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_038781e8781fc505)]
    #[bench::space_run(args = (8usize), setup = setup_rust_038781e8781fc505)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_038781e8781fc505)]
    #[bench::alternating(args = (10usize), setup = setup_rust_038781e8781fc505)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_038781e8781fc505)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_038781e8781fc505)]
    fn rust_038781e8781fc505(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_038781e8781fc505"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_038781e8781fc505(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_038781E8781FC505,
        GROUP_NAME,
        "count_rust_memtotal_s_t_d_038781e8781fc505"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_038781e8781fc505)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_038781e8781fc505)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_038781e8781fc505)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_038781e8781fc505)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_038781e8781fc505)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_038781e8781fc505)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_038781e8781fc505)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_038781e8781fc505)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_038781e8781fc505)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_038781e8781fc505)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_038781e8781fc505)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_038781e8781fc505)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_038781e8781fc505)]
    fn reference_038781e8781fc505(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_038781e8781fc505"
        );
        std::hint::black_box(result)
    }
    fn setup_native_395c526123d7ae61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_395C526123D7AE61,
        GROUP_NAME,
        "count_pcre_memfree_s_t_d_395c526123d7ae61"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_395c526123d7ae61)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_395c526123d7ae61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_395c526123d7ae61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_395c526123d7ae61)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_395c526123d7ae61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_395c526123d7ae61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_395c526123d7ae61)]
    #[bench::zero_run(args = (7usize), setup = setup_native_395c526123d7ae61)]
    #[bench::space_run(args = (8usize), setup = setup_native_395c526123d7ae61)]
    #[bench::newline_run(args = (9usize), setup = setup_native_395c526123d7ae61)]
    #[bench::alternating(args = (10usize), setup = setup_native_395c526123d7ae61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_395c526123d7ae61)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_395c526123d7ae61)]
    fn native_395c526123d7ae61(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_395c526123d7ae61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_395c526123d7ae61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_395C526123D7AE61,
        GROUP_NAME,
        "count_rust_memfree_s_t_d_395c526123d7ae61"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_395c526123d7ae61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_395c526123d7ae61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_395c526123d7ae61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_395c526123d7ae61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_395c526123d7ae61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_395c526123d7ae61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_395c526123d7ae61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_395c526123d7ae61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_395c526123d7ae61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_395c526123d7ae61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_395c526123d7ae61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_395c526123d7ae61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_395c526123d7ae61)]
    fn rust_395c526123d7ae61(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_395c526123d7ae61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_395c526123d7ae61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_395C526123D7AE61,
        GROUP_NAME,
        "count_rust_memfree_s_t_d_395c526123d7ae61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_395c526123d7ae61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_395c526123d7ae61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_395c526123d7ae61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_395c526123d7ae61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_395c526123d7ae61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_395c526123d7ae61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_395c526123d7ae61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_395c526123d7ae61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_395c526123d7ae61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_395c526123d7ae61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_395c526123d7ae61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_395c526123d7ae61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_395c526123d7ae61)]
    fn reference_395c526123d7ae61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_395c526123d7ae61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8776af4ddaee7017(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8776AF4DDAEE7017,
        GROUP_NAME,
        "count_rust_format_s_s_8776af4ddaee7017"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8776af4ddaee7017)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8776af4ddaee7017)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8776af4ddaee7017)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8776af4ddaee7017)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8776af4ddaee7017)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8776af4ddaee7017)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8776af4ddaee7017)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8776af4ddaee7017)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8776af4ddaee7017)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8776af4ddaee7017)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8776af4ddaee7017)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8776af4ddaee7017)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8776af4ddaee7017)]
    fn rust_8776af4ddaee7017(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8776af4ddaee7017"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8776af4ddaee7017(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8776AF4DDAEE7017,
        GROUP_NAME,
        "count_rust_format_s_s_8776af4ddaee7017"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8776af4ddaee7017)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8776af4ddaee7017)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8776af4ddaee7017)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8776af4ddaee7017)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8776af4ddaee7017)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8776af4ddaee7017)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8776af4ddaee7017)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8776af4ddaee7017)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8776af4ddaee7017)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8776af4ddaee7017)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8776af4ddaee7017)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8776af4ddaee7017)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8776af4ddaee7017)]
    fn reference_8776af4ddaee7017(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8776af4ddaee7017"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9570e5ba14134a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9570E5BA14134A5,
        GROUP_NAME,
        "count_pcre_using_s_w_s_f9570e5ba14134a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9570e5ba14134a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9570e5ba14134a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9570e5ba14134a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9570e5ba14134a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9570e5ba14134a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9570e5ba14134a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9570e5ba14134a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9570e5ba14134a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9570e5ba14134a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9570e5ba14134a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9570e5ba14134a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9570e5ba14134a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9570e5ba14134a5)]
    fn native_f9570e5ba14134a5(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9570e5ba14134a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9570e5ba14134a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9570E5BA14134A5,
        GROUP_NAME,
        "count_rust_using_s_w_s_f9570e5ba14134a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9570e5ba14134a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9570e5ba14134a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9570e5ba14134a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9570e5ba14134a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9570e5ba14134a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9570e5ba14134a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9570e5ba14134a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9570e5ba14134a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9570e5ba14134a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9570e5ba14134a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9570e5ba14134a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9570e5ba14134a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9570e5ba14134a5)]
    fn rust_f9570e5ba14134a5(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9570e5ba14134a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9570e5ba14134a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9570E5BA14134A5,
        GROUP_NAME,
        "count_rust_using_s_w_s_f9570e5ba14134a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9570e5ba14134a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9570e5ba14134a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9570e5ba14134a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9570e5ba14134a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9570e5ba14134a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9570e5ba14134a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9570e5ba14134a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9570e5ba14134a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9570e5ba14134a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9570e5ba14134a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9570e5ba14134a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9570e5ba14134a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9570e5ba14134a5)]
    fn reference_f9570e5ba14134a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9570e5ba14134a5"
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
                criterion::BenchmarkId::new(NATIVE_1F8CFDFB954E670F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f8cfdfb954e670f(regime);
                    bencher.iter(|| native_1f8cfdfb954e670f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F8CFDFB954E670F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f8cfdfb954e670f(regime);
                    bencher.iter(|| rust_1f8cfdfb954e670f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F8CFDFB954E670F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f8cfdfb954e670f(regime);
                    bencher.iter(|| reference_1f8cfdfb954e670f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAC051A279DF131B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eac051a279df131b(regime);
                    bencher.iter(|| rust_eac051a279df131b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAC051A279DF131B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eac051a279df131b(regime);
                    bencher.iter(|| reference_eac051a279df131b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE8FB79B55221D10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae8fb79b55221d10(regime);
                    bencher.iter(|| rust_ae8fb79b55221d10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE8FB79B55221D10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae8fb79b55221d10(regime);
                    bencher.iter(|| reference_ae8fb79b55221d10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C43D40A11B595A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c43d40a11b595a1(regime);
                    bencher.iter(|| rust_0c43d40a11b595a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C43D40A11B595A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c43d40a11b595a1(regime);
                    bencher.iter(|| reference_0c43d40a11b595a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51F42333E88AE1ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51f42333e88ae1ed(regime);
                    bencher.iter(|| rust_51f42333e88ae1ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51F42333E88AE1ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51f42333e88ae1ed(regime);
                    bencher.iter(|| reference_51f42333e88ae1ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F87AC434A6723BEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f87ac434a6723bec(regime);
                    bencher.iter(|| rust_f87ac434a6723bec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F87AC434A6723BEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f87ac434a6723bec(regime);
                    bencher.iter(|| reference_f87ac434a6723bec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5FA0400D12D127FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5fa0400d12d127fc(regime);
                    bencher.iter(|| rust_5fa0400d12d127fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FA0400D12D127FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5fa0400d12d127fc(regime);
                    bencher.iter(|| reference_5fa0400d12d127fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAB42A2EFB1A34B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cab42a2efb1a34b1(regime);
                    bencher.iter(|| rust_cab42a2efb1a34b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAB42A2EFB1A34B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cab42a2efb1a34b1(regime);
                    bencher.iter(|| reference_cab42a2efb1a34b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_61D27CD63D9B708B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_61d27cd63d9b708b(regime);
                    bencher.iter(|| native_61d27cd63d9b708b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61D27CD63D9B708B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61d27cd63d9b708b(regime);
                    bencher.iter(|| rust_61d27cd63d9b708b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61D27CD63D9B708B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61d27cd63d9b708b(regime);
                    bencher.iter(|| reference_61d27cd63d9b708b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5140529547EB1D91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5140529547eb1d91(regime);
                    bencher.iter(|| rust_5140529547eb1d91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5140529547EB1D91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5140529547eb1d91(regime);
                    bencher.iter(|| reference_5140529547eb1d91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_717A25589FEE17A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_717a25589fee17a2(regime);
                    bencher.iter(|| rust_717a25589fee17a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_717A25589FEE17A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_717a25589fee17a2(regime);
                    bencher.iter(|| reference_717a25589fee17a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64FDBEDFBB8B26A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64fdbedfbb8b26a9(regime);
                    bencher.iter(|| rust_64fdbedfbb8b26a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64FDBEDFBB8B26A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64fdbedfbb8b26a9(regime);
                    bencher.iter(|| reference_64fdbedfbb8b26a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49FA699FB65C16FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49fa699fb65c16fc(regime);
                    bencher.iter(|| rust_49fa699fb65c16fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49FA699FB65C16FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49fa699fb65c16fc(regime);
                    bencher.iter(|| reference_49fa699fb65c16fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89B3524606DAEEAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89b3524606daeead(regime);
                    bencher.iter(|| rust_89b3524606daeead(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89B3524606DAEEAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89b3524606daeead(regime);
                    bencher.iter(|| reference_89b3524606daeead(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E7E6EF4C9276CDBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e7e6ef4c9276cdbb(regime);
                    bencher.iter(|| native_e7e6ef4c9276cdbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7E6EF4C9276CDBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7e6ef4c9276cdbb(regime);
                    bencher.iter(|| rust_e7e6ef4c9276cdbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7E6EF4C9276CDBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7e6ef4c9276cdbb(regime);
                    bencher.iter(|| reference_e7e6ef4c9276cdbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_880D3D18276299C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_880d3d18276299c8(regime);
                    bencher.iter(|| native_880d3d18276299c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_880D3D18276299C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_880d3d18276299c8(regime);
                    bencher.iter(|| rust_880d3d18276299c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_880D3D18276299C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_880d3d18276299c8(regime);
                    bencher.iter(|| reference_880d3d18276299c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ABB063C0EA892FE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_abb063c0ea892fe0(regime);
                    bencher.iter(|| native_abb063c0ea892fe0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABB063C0EA892FE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abb063c0ea892fe0(regime);
                    bencher.iter(|| rust_abb063c0ea892fe0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABB063C0EA892FE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abb063c0ea892fe0(regime);
                    bencher.iter(|| reference_abb063c0ea892fe0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6615693AA8095846.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6615693aa8095846(regime);
                    bencher.iter(|| rust_6615693aa8095846(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6615693AA8095846.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6615693aa8095846(regime);
                    bencher.iter(|| reference_6615693aa8095846(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71E39376D79C51ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71e39376d79c51ed(regime);
                    bencher.iter(|| rust_71e39376d79c51ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71E39376D79C51ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71e39376d79c51ed(regime);
                    bencher.iter(|| reference_71e39376d79c51ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33EF2A3CB0C6B5B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33ef2a3cb0c6b5b7(regime);
                    bencher.iter(|| rust_33ef2a3cb0c6b5b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33EF2A3CB0C6B5B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33ef2a3cb0c6b5b7(regime);
                    bencher.iter(|| reference_33ef2a3cb0c6b5b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_429563273F849549.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_429563273f849549(regime);
                    bencher.iter(|| native_429563273f849549(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_429563273F849549.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_429563273f849549(regime);
                    bencher.iter(|| rust_429563273f849549(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_429563273F849549.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_429563273f849549(regime);
                    bencher.iter(|| reference_429563273f849549(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4EC49B8E2E2304A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ec49b8e2e2304a1(regime);
                    bencher.iter(|| rust_4ec49b8e2e2304a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4EC49B8E2E2304A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ec49b8e2e2304a1(regime);
                    bencher.iter(|| reference_4ec49b8e2e2304a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6CA85099EADA7EAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ca85099eada7eaa(regime);
                    bencher.iter(|| native_6ca85099eada7eaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CA85099EADA7EAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ca85099eada7eaa(regime);
                    bencher.iter(|| rust_6ca85099eada7eaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CA85099EADA7EAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ca85099eada7eaa(regime);
                    bencher.iter(|| reference_6ca85099eada7eaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7ACBC9BB24A03F53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7acbc9bb24a03f53(regime);
                    bencher.iter(|| native_7acbc9bb24a03f53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7ACBC9BB24A03F53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7acbc9bb24a03f53(regime);
                    bencher.iter(|| rust_7acbc9bb24a03f53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7ACBC9BB24A03F53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7acbc9bb24a03f53(regime);
                    bencher.iter(|| reference_7acbc9bb24a03f53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98A9125DA69AF679.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98a9125da69af679(regime);
                    bencher.iter(|| native_98a9125da69af679(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98A9125DA69AF679.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98a9125da69af679(regime);
                    bencher.iter(|| rust_98a9125da69af679(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98A9125DA69AF679.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98a9125da69af679(regime);
                    bencher.iter(|| reference_98a9125da69af679(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A851498878233CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a851498878233ce(regime);
                    bencher.iter(|| native_9a851498878233ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A851498878233CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a851498878233ce(regime);
                    bencher.iter(|| rust_9a851498878233ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A851498878233CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a851498878233ce(regime);
                    bencher.iter(|| reference_9a851498878233ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2B01115624FB23B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2b01115624fb23b(regime);
                    bencher.iter(|| rust_a2b01115624fb23b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2B01115624FB23B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2b01115624fb23b(regime);
                    bencher.iter(|| reference_a2b01115624fb23b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A95D7E524DBECD20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a95d7e524dbecd20(regime);
                    bencher.iter(|| native_a95d7e524dbecd20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A95D7E524DBECD20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a95d7e524dbecd20(regime);
                    bencher.iter(|| rust_a95d7e524dbecd20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A95D7E524DBECD20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a95d7e524dbecd20(regime);
                    bencher.iter(|| reference_a95d7e524dbecd20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_038781E8781FC505.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_038781e8781fc505(regime);
                    bencher.iter(|| native_038781e8781fc505(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_038781E8781FC505.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_038781e8781fc505(regime);
                    bencher.iter(|| rust_038781e8781fc505(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_038781E8781FC505.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_038781e8781fc505(regime);
                    bencher.iter(|| reference_038781e8781fc505(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_395C526123D7AE61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_395c526123d7ae61(regime);
                    bencher.iter(|| native_395c526123d7ae61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_395C526123D7AE61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_395c526123d7ae61(regime);
                    bencher.iter(|| rust_395c526123d7ae61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_395C526123D7AE61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_395c526123d7ae61(regime);
                    bencher.iter(|| reference_395c526123d7ae61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8776AF4DDAEE7017.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8776af4ddaee7017(regime);
                    bencher.iter(|| rust_8776af4ddaee7017(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8776AF4DDAEE7017.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8776af4ddaee7017(regime);
                    bencher.iter(|| reference_8776af4ddaee7017(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9570E5BA14134A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9570e5ba14134a5(regime);
                    bencher.iter(|| native_f9570e5ba14134a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9570E5BA14134A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9570e5ba14134a5(regime);
                    bencher.iter(|| rust_f9570e5ba14134a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9570E5BA14134A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9570e5ba14134a5(regime);
                    bencher.iter(|| reference_f9570e5ba14134a5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_1F8CFDFB954E670F , RUST_1F8CFDFB954E670F , REFERENCE_1F8CFDFB954E670F , RUST_EAC051A279DF131B , REFERENCE_EAC051A279DF131B , RUST_AE8FB79B55221D10 , REFERENCE_AE8FB79B55221D10 , RUST_0C43D40A11B595A1 , REFERENCE_0C43D40A11B595A1 , RUST_51F42333E88AE1ED , REFERENCE_51F42333E88AE1ED , RUST_F87AC434A6723BEC , REFERENCE_F87AC434A6723BEC , RUST_5FA0400D12D127FC , REFERENCE_5FA0400D12D127FC , RUST_CAB42A2EFB1A34B1 , REFERENCE_CAB42A2EFB1A34B1 , NATIVE_61D27CD63D9B708B , RUST_61D27CD63D9B708B , REFERENCE_61D27CD63D9B708B , RUST_5140529547EB1D91 , REFERENCE_5140529547EB1D91 , RUST_717A25589FEE17A2 , REFERENCE_717A25589FEE17A2 , RUST_64FDBEDFBB8B26A9 , REFERENCE_64FDBEDFBB8B26A9 , RUST_49FA699FB65C16FC , REFERENCE_49FA699FB65C16FC , RUST_89B3524606DAEEAD , REFERENCE_89B3524606DAEEAD , NATIVE_E7E6EF4C9276CDBB , RUST_E7E6EF4C9276CDBB , REFERENCE_E7E6EF4C9276CDBB , NATIVE_880D3D18276299C8 , RUST_880D3D18276299C8 , REFERENCE_880D3D18276299C8 , NATIVE_ABB063C0EA892FE0 , RUST_ABB063C0EA892FE0 , REFERENCE_ABB063C0EA892FE0 , RUST_6615693AA8095846 , REFERENCE_6615693AA8095846 , RUST_71E39376D79C51ED , REFERENCE_71E39376D79C51ED , RUST_33EF2A3CB0C6B5B7 , REFERENCE_33EF2A3CB0C6B5B7 , NATIVE_429563273F849549 , RUST_429563273F849549 , REFERENCE_429563273F849549 , RUST_4EC49B8E2E2304A1 , REFERENCE_4EC49B8E2E2304A1 , NATIVE_6CA85099EADA7EAA , RUST_6CA85099EADA7EAA , REFERENCE_6CA85099EADA7EAA , NATIVE_7ACBC9BB24A03F53 , RUST_7ACBC9BB24A03F53 , REFERENCE_7ACBC9BB24A03F53 , NATIVE_98A9125DA69AF679 , RUST_98A9125DA69AF679 , REFERENCE_98A9125DA69AF679 , NATIVE_9A851498878233CE , RUST_9A851498878233CE , REFERENCE_9A851498878233CE , RUST_A2B01115624FB23B , REFERENCE_A2B01115624FB23B , NATIVE_A95D7E524DBECD20 , RUST_A95D7E524DBECD20 , REFERENCE_A95D7E524DBECD20 , NATIVE_038781E8781FC505 , RUST_038781E8781FC505 , REFERENCE_038781E8781FC505 , NATIVE_395C526123D7AE61 , RUST_395C526123D7AE61 , REFERENCE_395C526123D7AE61 , RUST_8776AF4DDAEE7017 , REFERENCE_8776AF4DDAEE7017 , NATIVE_F9570E5BA14134A5 , RUST_F9570E5BA14134A5 , REFERENCE_F9570E5BA14134A5] , } , } ,);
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
