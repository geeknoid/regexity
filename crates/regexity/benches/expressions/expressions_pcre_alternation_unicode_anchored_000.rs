//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_anchored_000";
regexity::regex!(Native0, "((^|,)chrome:.*)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "((^|,)chrome:.*)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(^\".*\"$|^'.*'$)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(^\".*\"$|^'.*'$)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(\\beval[\\t ]{0,500}\\([^)]|\\bassert[\\t ]{0,500}\\([^)])",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(\\beval[\\t ]{0,500}\\([^)]|\\bassert[\\t ]{0,500}\\([^)])",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "((?:^|\\s+)AND\\s+|(?:^|\\s+)OR\\s+)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "((?:^|\\s+)AND\\s+|(?:^|\\s+)OR\\s+)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "((\\$(?<message_bus>\\w+)$)|(^?(?<namespace>\\w+):))",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "((\\$(?<message_bus>\\w+)$)|(^?(?<namespace>\\w+):))",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(^v|\\d+\\.\\d+\\.\\d)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(^v|\\d+\\.\\d+\\.\\d)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(\\s+\\W+\\s+|^\\W+\\s+|\\s+)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(\\s+\\W+\\s+|^\\W+\\s+|\\s+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(Symbian|\\bS60(Version|V\\d)|\\bS60\\b|\\((Series 60|Windows Mobile|Palm OS|Bada); Opera Mini|Windows CE|Opera Mobi|BREW|Brew|Mobile; .{1,200}Firefox/|iPhone OS|Android|MobileSafari|Windows {0,2}Phone|\\(webOS/|PalmOS)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(Symbian|\\bS60(Version|V\\d)|\\bS60\\b|\\((Series 60|Windows Mobile|Palm OS|Bada); Opera Mini|Windows CE|Opera Mobi|BREW|Brew|Mobile; .{1,200}Firefox/|iPhone OS|Android|MobileSafari|Windows {0,2}Phone|\\(webOS/|PalmOS)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "((?:^|\\n)>*)([^\\n]*)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "((?:^|\\n)>*)([^\\n]*)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(.+?)(, CHANGE |$)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(.+?)(, CHANGE |$)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "([^=]+)=([^;]+)(;|$)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "([^=]+)=([^;]+)(;|$)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "([^\\s,]*?) CHANGE (.+?) (.+?)(, CHANGE |$)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "([^\\s,]*?) CHANGE (.+?) (.+?)(, CHANGE |$)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "([^\\.]*?)\\.(csv|xls[xt]?|o[dt]s)$",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "([^\\.]*?)\\.(csv|xls[xt]?|o[dt]s)$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "([^\\n]*)(\\n|$)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "([^\\n]*)(\\n|$)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(.*)/([^/]+)/(?:manifests|plugins|lib)/.+\\.(rb)$",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(.*)/([^/]+)/(?:manifests|plugins|lib)/.+\\.(rb)$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(\\n)\\n*__(?:DATA|END)__\\b.*\\z",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(\\n)\\n*__(?:DATA|END)__\\b.*\\z", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+) Mobile(?:[ /]|$)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+) Mobile(?:[ /]|$)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(Whale)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+) Mobile(?:[ /]|$)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(Whale)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+) Mobile(?:[ /]|$)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(Firefox)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|$)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(Firefox)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|$)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(^/?|\\/|\\,)([a-zA-Z]+)\\=([^\\/\\,]+)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(^/?|\\/|\\,)([a-zA-Z]+)\\=([^\\/\\,]+)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "([a-zA-Z\\-_\\d\\.]*\\.php|js\\/[a-zA-Z\\-_\\d\\/\\.]*\\.js)$",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "([a-zA-Z\\-_\\d\\.]*\\.php|js\\/[a-zA-Z\\-_\\d\\/\\.]*\\.js)$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(Template.php|TemplateWrapper.php)$",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(Template.php|TemplateWrapper.php)$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(^|\\n=cut\\b.+?\\n+)[^=\\s].+?\\n(\\n=\\w+|\\z)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(^|\\n=cut\\b.+?\\n+)[^=\\s].+?\\n(\\n=\\w+|\\z)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(^|[^\\\\])(_|%)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(^|[^\\\\])(_|%)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(^|\\s)(www.\\S+|[a-z]+://\\S+)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(^|\\s)(www.\\S+|[a-z]+://\\S+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(^|[^\\\\])['\"]", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(^|[^\\\\])['\"]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(^|\\s|>)https?://", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(^|\\s|>)https?://", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(?i)(^|;)\\s*(\\*|!|REM\\s+?).*", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(?i)(^|;)\\s*(\\*|!|REM\\s+?).*", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(\\d+|\\b)(alpha|beta|preview|rc|dev|canary|snapshot)(\\d+|\\b)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(\\d+|\\b)(alpha|beta|preview|rc|dev|canary|snapshot)(\\d+|\\b)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(is not|not \\w+)$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(is not|not \\w+)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(x86_64|aarch64)\\ (\\d+)\\.(\\d+)\\.(\\d+).{0,100}Chrome.{0,100}(?:CitrixChromeApp)$",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(x86_64|aarch64)\\ (\\d+)\\.(\\d+)\\.(\\d+).{0,100}Chrome.{0,100}(?:CitrixChromeApp)$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(CONSTRAINT|UNIQUE|INDEX)[\\s\\t`\"]*$",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(CONSTRAINT|UNIQUE|INDEX)[\\s\\t`\"]*$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 601usize,
        id: "c04ae724a587aaab",
        pattern: "((^|,)chrome:.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Common.php",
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
        index: 2884usize,
        id: "4dc25e47b292c9ca",
        pattern: "(^\".*\"$|^'.*'$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/markdown_processor/fixer/base.rb",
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
        index: 2710usize,
        id: "ccb11acf59c7bc84",
        pattern: "(\\beval[\\t ]{0,500}\\([^)]|\\bassert[\\t ]{0,500}\\([^)])",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 568usize,
        id: "7531ef06d9512e34",
        pattern: "((?:^|\\s+)AND\\s+|(?:^|\\s+)OR\\s+)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/DB_query_builder.php",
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
        index: 589usize,
        id: "2ad259fbde97dda2",
        pattern: "((\\$(?<message_bus>\\w+)$)|(^?(?<namespace>\\w+):))",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/tasks/redis.rake",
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
        index: 2925usize,
        id: "a553feafd6f86a2e",
        pattern: "(^v|\\d+\\.\\d+\\.\\d)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/version/vpp.pm",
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
        index: 2837usize,
        id: "5d372dcd847f0a26",
        pattern: "(\\s+\\W+\\s+|^\\W+\\s+|\\s+)",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/helpers/BaseStringHelper.php",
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
        index: 2175usize,
        id: "7bf74283a1a0a69d",
        pattern: "(Symbian|\\bS60(Version|V\\d)|\\bS60\\b|\\((Series 60|Windows Mobile|Palm OS|Bada); Opera Mini|Windows CE|Opera Mobi|BREW|Brew|Mobile; .{1,200}Firefox/|iPhone OS|Android|MobileSafari|Windows {0,2}Phone|\\(webOS/|PalmOS)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 567usize,
        id: "18bb49436595ba01",
        pattern: "((?:^|\\n)>*)([^\\n]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_html2text.php",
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
        index: 721usize,
        id: "1e38fab656e8dae3",
        pattern: "(.+?)(, CHANGE |$)",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/PrestaShopBundle/Command/UpdateSchemaCommand.php",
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
        index: 2501usize,
        id: "f15db0c9fe95bd14",
        pattern: "([^=]+)=([^;]+)(;|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Console/Formatter/OutputFormatter.php",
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
        index: 2524usize,
        id: "7b006b6384bc4545",
        pattern: "([^\\s,]*?) CHANGE (.+?) (.+?)(, CHANGE |$)",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/PrestaShopBundle/Command/UpdateSchemaCommand.php",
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
        index: 2509usize,
        id: "7e79adb0d7007f08",
        pattern: "([^\\.]*?)\\.(csv|xls[xt]?|o[dt]s)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Core/Import/File/FileUploader.php",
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
        index: 2518usize,
        id: "62f130eb1d6c6603",
        pattern: "([^\\n]*)(\\n|$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/script/import_scripts/nabble.rb",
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
        index: 647usize,
        id: "5797d782b6f2ed57",
        pattern: "(.*)/([^/]+)/(?:manifests|plugins|lib)/.+\\.(rb)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/rdoc/parser/puppet_parser_core.rb",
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
        index: 2794usize,
        id: "ad322f069fd7c8f7",
        pattern: "(\\n)\\n*__(?:DATA|END)__\\b.*\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install.pm",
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
        index: 1890usize,
        id: "12cb1d302259355a",
        pattern: "(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+) Mobile(?:[ /]|$)",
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
        index: 2244usize,
        id: "16a06524dc473c31",
        pattern: "(Whale)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+) Mobile(?:[ /]|$)",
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
        index: 1949usize,
        id: "54ca467acf0eae46",
        pattern: "(Firefox)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|$)",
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
        index: 2889usize,
        id: "830c23e50608e187",
        pattern: "(^/?|\\/|\\,)([a-zA-Z]+)\\=([^\\/\\,]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Plugin/CertAuth/Controller/Component/Auth/CertificateAuthenticate.php",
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
        index: 2552usize,
        id: "39982b38613af2d6",
        pattern: "([a-zA-Z\\-_\\d\\.]*\\.php|js\\/[a-zA-Z\\-_\\d\\/\\.]*\\.js)$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Error/ErrorReport.php",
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
        index: 2183usize,
        id: "cfa0899686a78a79",
        pattern: "(Template.php|TemplateWrapper.php)$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Debugger.php",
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
        index: 2970usize,
        id: "85a094c559cfdfa4",
        pattern: "(^|\\n=cut\\b.+?\\n+)[^=\\s].+?\\n(\\n=\\w+|\\z)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install.pm",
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
        index: 2946usize,
        id: "b879c123cf5adad7",
        pattern: "(^|[^\\\\])(_|%)",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/ListDatabase.php",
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
        index: 2974usize,
        id: "aed131bc0c3035cc",
        pattern: "(^|\\s)(www.\\S+|[a-z]+://\\S+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_spellchecker.php",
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
        index: 2947usize,
        id: "5934c563a4292501",
        pattern: "(^|[^\\\\])['\"]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 2978usize,
        id: "87c5b51127fea98d",
        pattern: "(^|\\s|>)https?://",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-embed.php",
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
        index: 1464usize,
        id: "21b12f3f5c631f58",
        pattern: "(?i)(^|;)\\s*(\\*|!|REM\\s+?).*",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/mvextensions/mvbasic/blob/eabc68942a32b6420b832145f2defdff4ed6dff9/Syntaxes/QM.tmLanguage.json",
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
        index: 2769usize,
        id: "95c551302d4c6eee",
        pattern: "(\\d+|\\b)(alpha|beta|preview|rc|dev|canary|snapshot)(\\d+|\\b)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/dsl/version.rb",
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
        index: 3111usize,
        id: "dbeba58da4a99fd4",
        pattern: "(is not|not \\w+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/Expression/QueryExpression.php",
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
        index: 3246usize,
        id: "543bdcaaebaf14aa",
        pattern: "(x86_64|aarch64)\\ (\\d+)\\.(\\d+)\\.(\\d+).{0,100}Chrome.{0,100}(?:CitrixChromeApp)$",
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
        index: 1880usize,
        id: "7649e13493ebbc7d",
        pattern: "(CONSTRAINT|UNIQUE|INDEX)[\\s\\t`\"]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_db.php",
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
    fn setup_native_c04ae724a587aaab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C04AE724A587AAAB,
        GROUP_NAME,
        "count_pcre_chrome_c04ae724a587aaab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c04ae724a587aaab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c04ae724a587aaab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c04ae724a587aaab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c04ae724a587aaab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c04ae724a587aaab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c04ae724a587aaab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c04ae724a587aaab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c04ae724a587aaab)]
    #[bench::space_run(args = (8usize), setup = setup_native_c04ae724a587aaab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c04ae724a587aaab)]
    #[bench::alternating(args = (10usize), setup = setup_native_c04ae724a587aaab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c04ae724a587aaab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c04ae724a587aaab)]
    fn native_c04ae724a587aaab(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c04ae724a587aaab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c04ae724a587aaab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C04AE724A587AAAB,
        GROUP_NAME,
        "count_rust_chrome_c04ae724a587aaab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c04ae724a587aaab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c04ae724a587aaab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c04ae724a587aaab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c04ae724a587aaab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c04ae724a587aaab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c04ae724a587aaab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c04ae724a587aaab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c04ae724a587aaab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c04ae724a587aaab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c04ae724a587aaab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c04ae724a587aaab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c04ae724a587aaab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c04ae724a587aaab)]
    fn rust_c04ae724a587aaab(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c04ae724a587aaab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c04ae724a587aaab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C04AE724A587AAAB,
        GROUP_NAME,
        "count_rust_chrome_c04ae724a587aaab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c04ae724a587aaab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c04ae724a587aaab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c04ae724a587aaab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c04ae724a587aaab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c04ae724a587aaab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c04ae724a587aaab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c04ae724a587aaab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c04ae724a587aaab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c04ae724a587aaab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c04ae724a587aaab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c04ae724a587aaab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c04ae724a587aaab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c04ae724a587aaab)]
    fn reference_c04ae724a587aaab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c04ae724a587aaab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4dc25e47b292c9ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4DC25E47B292C9CA,
        GROUP_NAME,
        "count_pcre_pattern_4dc25e47b292c9ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4dc25e47b292c9ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4dc25e47b292c9ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4dc25e47b292c9ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4dc25e47b292c9ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4dc25e47b292c9ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4dc25e47b292c9ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4dc25e47b292c9ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4dc25e47b292c9ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_4dc25e47b292c9ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4dc25e47b292c9ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_4dc25e47b292c9ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4dc25e47b292c9ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4dc25e47b292c9ca)]
    fn native_4dc25e47b292c9ca(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4dc25e47b292c9ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4dc25e47b292c9ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DC25E47B292C9CA,
        GROUP_NAME,
        "count_rust_pattern_4dc25e47b292c9ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4dc25e47b292c9ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4dc25e47b292c9ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4dc25e47b292c9ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4dc25e47b292c9ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4dc25e47b292c9ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4dc25e47b292c9ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4dc25e47b292c9ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4dc25e47b292c9ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4dc25e47b292c9ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4dc25e47b292c9ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4dc25e47b292c9ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4dc25e47b292c9ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4dc25e47b292c9ca)]
    fn rust_4dc25e47b292c9ca(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4dc25e47b292c9ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4dc25e47b292c9ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DC25E47B292C9CA,
        GROUP_NAME,
        "count_rust_pattern_4dc25e47b292c9ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4dc25e47b292c9ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4dc25e47b292c9ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4dc25e47b292c9ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4dc25e47b292c9ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4dc25e47b292c9ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4dc25e47b292c9ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4dc25e47b292c9ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4dc25e47b292c9ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4dc25e47b292c9ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4dc25e47b292c9ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4dc25e47b292c9ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4dc25e47b292c9ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4dc25e47b292c9ca)]
    fn reference_4dc25e47b292c9ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4dc25e47b292c9ca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ccb11acf59c7bc84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CCB11ACF59C7BC84,
        GROUP_NAME,
        "count_pcre_beval_t_0_500_ccb11acf59c7bc84"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ccb11acf59c7bc84)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ccb11acf59c7bc84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ccb11acf59c7bc84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ccb11acf59c7bc84)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ccb11acf59c7bc84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ccb11acf59c7bc84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ccb11acf59c7bc84)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ccb11acf59c7bc84)]
    #[bench::space_run(args = (8usize), setup = setup_native_ccb11acf59c7bc84)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ccb11acf59c7bc84)]
    #[bench::alternating(args = (10usize), setup = setup_native_ccb11acf59c7bc84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ccb11acf59c7bc84)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ccb11acf59c7bc84)]
    fn native_ccb11acf59c7bc84(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ccb11acf59c7bc84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ccb11acf59c7bc84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCB11ACF59C7BC84,
        GROUP_NAME,
        "count_rust_beval_t_0_500_ccb11acf59c7bc84"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ccb11acf59c7bc84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccb11acf59c7bc84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccb11acf59c7bc84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccb11acf59c7bc84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccb11acf59c7bc84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccb11acf59c7bc84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccb11acf59c7bc84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccb11acf59c7bc84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccb11acf59c7bc84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccb11acf59c7bc84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccb11acf59c7bc84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccb11acf59c7bc84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccb11acf59c7bc84)]
    fn rust_ccb11acf59c7bc84(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccb11acf59c7bc84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccb11acf59c7bc84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCB11ACF59C7BC84,
        GROUP_NAME,
        "count_rust_beval_t_0_500_ccb11acf59c7bc84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccb11acf59c7bc84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccb11acf59c7bc84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccb11acf59c7bc84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccb11acf59c7bc84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccb11acf59c7bc84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccb11acf59c7bc84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccb11acf59c7bc84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccb11acf59c7bc84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccb11acf59c7bc84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccb11acf59c7bc84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccb11acf59c7bc84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccb11acf59c7bc84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccb11acf59c7bc84)]
    fn reference_ccb11acf59c7bc84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccb11acf59c7bc84"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7531ef06d9512e34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7531EF06D9512E34,
        GROUP_NAME,
        "count_pcre_s_and_s_s_7531ef06d9512e34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7531ef06d9512e34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7531ef06d9512e34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7531ef06d9512e34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7531ef06d9512e34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7531ef06d9512e34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7531ef06d9512e34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7531ef06d9512e34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7531ef06d9512e34)]
    #[bench::space_run(args = (8usize), setup = setup_native_7531ef06d9512e34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7531ef06d9512e34)]
    #[bench::alternating(args = (10usize), setup = setup_native_7531ef06d9512e34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7531ef06d9512e34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7531ef06d9512e34)]
    fn native_7531ef06d9512e34(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7531ef06d9512e34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7531ef06d9512e34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7531EF06D9512E34,
        GROUP_NAME,
        "count_rust_s_and_s_s_7531ef06d9512e34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7531ef06d9512e34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7531ef06d9512e34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7531ef06d9512e34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7531ef06d9512e34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7531ef06d9512e34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7531ef06d9512e34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7531ef06d9512e34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7531ef06d9512e34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7531ef06d9512e34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7531ef06d9512e34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7531ef06d9512e34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7531ef06d9512e34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7531ef06d9512e34)]
    fn rust_7531ef06d9512e34(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7531ef06d9512e34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7531ef06d9512e34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7531EF06D9512E34,
        GROUP_NAME,
        "count_rust_s_and_s_s_7531ef06d9512e34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7531ef06d9512e34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7531ef06d9512e34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7531ef06d9512e34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7531ef06d9512e34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7531ef06d9512e34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7531ef06d9512e34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7531ef06d9512e34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7531ef06d9512e34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7531ef06d9512e34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7531ef06d9512e34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7531ef06d9512e34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7531ef06d9512e34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7531ef06d9512e34)]
    fn reference_7531ef06d9512e34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7531ef06d9512e34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ad259fbde97dda2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2AD259FBDE97DDA2,
        GROUP_NAME,
        "count_pcre_message_bus_w_namespace_2ad259fbde97dda2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ad259fbde97dda2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ad259fbde97dda2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ad259fbde97dda2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ad259fbde97dda2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ad259fbde97dda2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ad259fbde97dda2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ad259fbde97dda2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ad259fbde97dda2)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ad259fbde97dda2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ad259fbde97dda2)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ad259fbde97dda2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ad259fbde97dda2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ad259fbde97dda2)]
    fn native_2ad259fbde97dda2(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ad259fbde97dda2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ad259fbde97dda2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2AD259FBDE97DDA2,
        GROUP_NAME,
        "count_rust_message_bus_w_namespace_2ad259fbde97dda2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ad259fbde97dda2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ad259fbde97dda2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ad259fbde97dda2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ad259fbde97dda2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ad259fbde97dda2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ad259fbde97dda2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ad259fbde97dda2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ad259fbde97dda2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ad259fbde97dda2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ad259fbde97dda2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ad259fbde97dda2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ad259fbde97dda2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ad259fbde97dda2)]
    fn rust_2ad259fbde97dda2(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ad259fbde97dda2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ad259fbde97dda2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2AD259FBDE97DDA2,
        GROUP_NAME,
        "count_rust_message_bus_w_namespace_2ad259fbde97dda2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ad259fbde97dda2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ad259fbde97dda2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ad259fbde97dda2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ad259fbde97dda2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ad259fbde97dda2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ad259fbde97dda2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ad259fbde97dda2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ad259fbde97dda2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ad259fbde97dda2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ad259fbde97dda2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ad259fbde97dda2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ad259fbde97dda2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ad259fbde97dda2)]
    fn reference_2ad259fbde97dda2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ad259fbde97dda2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a553feafd6f86a2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A553FEAFD6F86A2E,
        GROUP_NAME,
        "count_pcre_v_d_d_d_a553feafd6f86a2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a553feafd6f86a2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a553feafd6f86a2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a553feafd6f86a2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a553feafd6f86a2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a553feafd6f86a2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a553feafd6f86a2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a553feafd6f86a2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a553feafd6f86a2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a553feafd6f86a2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a553feafd6f86a2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a553feafd6f86a2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a553feafd6f86a2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a553feafd6f86a2e)]
    fn native_a553feafd6f86a2e(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a553feafd6f86a2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a553feafd6f86a2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A553FEAFD6F86A2E,
        GROUP_NAME,
        "count_rust_v_d_d_d_a553feafd6f86a2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a553feafd6f86a2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a553feafd6f86a2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a553feafd6f86a2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a553feafd6f86a2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a553feafd6f86a2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a553feafd6f86a2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a553feafd6f86a2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a553feafd6f86a2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a553feafd6f86a2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a553feafd6f86a2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a553feafd6f86a2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a553feafd6f86a2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a553feafd6f86a2e)]
    fn rust_a553feafd6f86a2e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a553feafd6f86a2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a553feafd6f86a2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A553FEAFD6F86A2E,
        GROUP_NAME,
        "count_rust_v_d_d_d_a553feafd6f86a2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a553feafd6f86a2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a553feafd6f86a2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a553feafd6f86a2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a553feafd6f86a2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a553feafd6f86a2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a553feafd6f86a2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a553feafd6f86a2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a553feafd6f86a2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a553feafd6f86a2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a553feafd6f86a2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a553feafd6f86a2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a553feafd6f86a2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a553feafd6f86a2e)]
    fn reference_a553feafd6f86a2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a553feafd6f86a2e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5d372dcd847f0a26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5D372DCD847F0A26,
        GROUP_NAME,
        "count_pcre_s_w_s_w_5d372dcd847f0a26"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5d372dcd847f0a26)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5d372dcd847f0a26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5d372dcd847f0a26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5d372dcd847f0a26)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5d372dcd847f0a26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5d372dcd847f0a26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5d372dcd847f0a26)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5d372dcd847f0a26)]
    #[bench::space_run(args = (8usize), setup = setup_native_5d372dcd847f0a26)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5d372dcd847f0a26)]
    #[bench::alternating(args = (10usize), setup = setup_native_5d372dcd847f0a26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5d372dcd847f0a26)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5d372dcd847f0a26)]
    fn native_5d372dcd847f0a26(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5d372dcd847f0a26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d372dcd847f0a26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D372DCD847F0A26,
        GROUP_NAME,
        "count_rust_s_w_s_w_5d372dcd847f0a26"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d372dcd847f0a26)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d372dcd847f0a26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d372dcd847f0a26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d372dcd847f0a26)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d372dcd847f0a26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d372dcd847f0a26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d372dcd847f0a26)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d372dcd847f0a26)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d372dcd847f0a26)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d372dcd847f0a26)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d372dcd847f0a26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d372dcd847f0a26)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d372dcd847f0a26)]
    fn rust_5d372dcd847f0a26(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d372dcd847f0a26"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d372dcd847f0a26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D372DCD847F0A26,
        GROUP_NAME,
        "count_rust_s_w_s_w_5d372dcd847f0a26"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d372dcd847f0a26)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d372dcd847f0a26)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d372dcd847f0a26)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d372dcd847f0a26)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d372dcd847f0a26)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d372dcd847f0a26)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d372dcd847f0a26)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d372dcd847f0a26)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d372dcd847f0a26)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d372dcd847f0a26)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d372dcd847f0a26)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d372dcd847f0a26)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d372dcd847f0a26)]
    fn reference_5d372dcd847f0a26(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d372dcd847f0a26"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7bf74283a1a0a69d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BF74283A1A0A69D,
        GROUP_NAME,
        "count_pcre_symbian_bs60_version_v_7bf74283a1a0a69d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bf74283a1a0a69d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bf74283a1a0a69d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bf74283a1a0a69d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bf74283a1a0a69d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bf74283a1a0a69d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bf74283a1a0a69d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bf74283a1a0a69d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bf74283a1a0a69d)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bf74283a1a0a69d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bf74283a1a0a69d)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bf74283a1a0a69d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bf74283a1a0a69d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bf74283a1a0a69d)]
    fn native_7bf74283a1a0a69d(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bf74283a1a0a69d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bf74283a1a0a69d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BF74283A1A0A69D,
        GROUP_NAME,
        "count_rust_symbian_bs60_version_v_7bf74283a1a0a69d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bf74283a1a0a69d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bf74283a1a0a69d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bf74283a1a0a69d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bf74283a1a0a69d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bf74283a1a0a69d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bf74283a1a0a69d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bf74283a1a0a69d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bf74283a1a0a69d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bf74283a1a0a69d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bf74283a1a0a69d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bf74283a1a0a69d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bf74283a1a0a69d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bf74283a1a0a69d)]
    fn rust_7bf74283a1a0a69d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bf74283a1a0a69d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bf74283a1a0a69d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BF74283A1A0A69D,
        GROUP_NAME,
        "count_rust_symbian_bs60_version_v_7bf74283a1a0a69d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bf74283a1a0a69d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bf74283a1a0a69d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bf74283a1a0a69d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bf74283a1a0a69d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bf74283a1a0a69d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bf74283a1a0a69d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bf74283a1a0a69d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bf74283a1a0a69d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bf74283a1a0a69d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bf74283a1a0a69d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bf74283a1a0a69d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bf74283a1a0a69d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bf74283a1a0a69d)]
    fn reference_7bf74283a1a0a69d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bf74283a1a0a69d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18bb49436595ba01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_18BB49436595BA01, GROUP_NAME, "count_pcre_n_n_18bb49436595ba01")]
    #[bench::empty(args = (0usize), setup = setup_native_18bb49436595ba01)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18bb49436595ba01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18bb49436595ba01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18bb49436595ba01)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18bb49436595ba01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18bb49436595ba01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18bb49436595ba01)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18bb49436595ba01)]
    #[bench::space_run(args = (8usize), setup = setup_native_18bb49436595ba01)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18bb49436595ba01)]
    #[bench::alternating(args = (10usize), setup = setup_native_18bb49436595ba01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18bb49436595ba01)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18bb49436595ba01)]
    fn native_18bb49436595ba01(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18bb49436595ba01"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18bb49436595ba01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_18BB49436595BA01, GROUP_NAME, "count_rust_n_n_18bb49436595ba01")]
    #[bench::empty(args = (0usize), setup = setup_rust_18bb49436595ba01)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18bb49436595ba01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18bb49436595ba01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18bb49436595ba01)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18bb49436595ba01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18bb49436595ba01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18bb49436595ba01)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18bb49436595ba01)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18bb49436595ba01)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18bb49436595ba01)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18bb49436595ba01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18bb49436595ba01)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18bb49436595ba01)]
    fn rust_18bb49436595ba01(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18bb49436595ba01"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18bb49436595ba01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18BB49436595BA01,
        GROUP_NAME,
        "count_rust_n_n_18bb49436595ba01"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18bb49436595ba01)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18bb49436595ba01)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18bb49436595ba01)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18bb49436595ba01)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18bb49436595ba01)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18bb49436595ba01)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18bb49436595ba01)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18bb49436595ba01)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18bb49436595ba01)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18bb49436595ba01)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18bb49436595ba01)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18bb49436595ba01)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18bb49436595ba01)]
    fn reference_18bb49436595ba01(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18bb49436595ba01"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e38fab656e8dae3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E38FAB656E8DAE3,
        GROUP_NAME,
        "count_pcre_change_1e38fab656e8dae3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e38fab656e8dae3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e38fab656e8dae3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e38fab656e8dae3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e38fab656e8dae3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e38fab656e8dae3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e38fab656e8dae3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e38fab656e8dae3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e38fab656e8dae3)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e38fab656e8dae3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e38fab656e8dae3)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e38fab656e8dae3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e38fab656e8dae3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e38fab656e8dae3)]
    fn native_1e38fab656e8dae3(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e38fab656e8dae3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e38fab656e8dae3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E38FAB656E8DAE3,
        GROUP_NAME,
        "count_rust_change_1e38fab656e8dae3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e38fab656e8dae3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e38fab656e8dae3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e38fab656e8dae3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e38fab656e8dae3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e38fab656e8dae3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e38fab656e8dae3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e38fab656e8dae3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e38fab656e8dae3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e38fab656e8dae3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e38fab656e8dae3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e38fab656e8dae3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e38fab656e8dae3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e38fab656e8dae3)]
    fn rust_1e38fab656e8dae3(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e38fab656e8dae3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e38fab656e8dae3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E38FAB656E8DAE3,
        GROUP_NAME,
        "count_rust_change_1e38fab656e8dae3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e38fab656e8dae3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e38fab656e8dae3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e38fab656e8dae3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e38fab656e8dae3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e38fab656e8dae3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e38fab656e8dae3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e38fab656e8dae3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e38fab656e8dae3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e38fab656e8dae3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e38fab656e8dae3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e38fab656e8dae3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e38fab656e8dae3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e38fab656e8dae3)]
    fn reference_1e38fab656e8dae3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e38fab656e8dae3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f15db0c9fe95bd14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F15DB0C9FE95BD14,
        GROUP_NAME,
        "count_pcre_pattern_f15db0c9fe95bd14"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f15db0c9fe95bd14)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f15db0c9fe95bd14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f15db0c9fe95bd14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f15db0c9fe95bd14)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f15db0c9fe95bd14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f15db0c9fe95bd14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f15db0c9fe95bd14)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f15db0c9fe95bd14)]
    #[bench::space_run(args = (8usize), setup = setup_native_f15db0c9fe95bd14)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f15db0c9fe95bd14)]
    #[bench::alternating(args = (10usize), setup = setup_native_f15db0c9fe95bd14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f15db0c9fe95bd14)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f15db0c9fe95bd14)]
    fn native_f15db0c9fe95bd14(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f15db0c9fe95bd14"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f15db0c9fe95bd14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F15DB0C9FE95BD14,
        GROUP_NAME,
        "count_rust_pattern_f15db0c9fe95bd14"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f15db0c9fe95bd14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f15db0c9fe95bd14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f15db0c9fe95bd14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f15db0c9fe95bd14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f15db0c9fe95bd14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f15db0c9fe95bd14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f15db0c9fe95bd14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f15db0c9fe95bd14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f15db0c9fe95bd14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f15db0c9fe95bd14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f15db0c9fe95bd14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f15db0c9fe95bd14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f15db0c9fe95bd14)]
    fn rust_f15db0c9fe95bd14(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f15db0c9fe95bd14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f15db0c9fe95bd14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F15DB0C9FE95BD14,
        GROUP_NAME,
        "count_rust_pattern_f15db0c9fe95bd14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f15db0c9fe95bd14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f15db0c9fe95bd14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f15db0c9fe95bd14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f15db0c9fe95bd14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f15db0c9fe95bd14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f15db0c9fe95bd14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f15db0c9fe95bd14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f15db0c9fe95bd14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f15db0c9fe95bd14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f15db0c9fe95bd14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f15db0c9fe95bd14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f15db0c9fe95bd14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f15db0c9fe95bd14)]
    fn reference_f15db0c9fe95bd14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f15db0c9fe95bd14"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b006b6384bc4545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B006B6384BC4545,
        GROUP_NAME,
        "count_pcre_s_change_change_7b006b6384bc4545"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b006b6384bc4545)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b006b6384bc4545)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b006b6384bc4545)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b006b6384bc4545)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b006b6384bc4545)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b006b6384bc4545)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b006b6384bc4545)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b006b6384bc4545)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b006b6384bc4545)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b006b6384bc4545)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b006b6384bc4545)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b006b6384bc4545)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b006b6384bc4545)]
    fn native_7b006b6384bc4545(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b006b6384bc4545"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b006b6384bc4545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B006B6384BC4545,
        GROUP_NAME,
        "count_rust_s_change_change_7b006b6384bc4545"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b006b6384bc4545)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b006b6384bc4545)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b006b6384bc4545)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b006b6384bc4545)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b006b6384bc4545)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b006b6384bc4545)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b006b6384bc4545)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b006b6384bc4545)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b006b6384bc4545)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b006b6384bc4545)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b006b6384bc4545)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b006b6384bc4545)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b006b6384bc4545)]
    fn rust_7b006b6384bc4545(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b006b6384bc4545"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b006b6384bc4545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B006B6384BC4545,
        GROUP_NAME,
        "count_rust_s_change_change_7b006b6384bc4545"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b006b6384bc4545)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b006b6384bc4545)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b006b6384bc4545)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b006b6384bc4545)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b006b6384bc4545)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b006b6384bc4545)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b006b6384bc4545)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b006b6384bc4545)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b006b6384bc4545)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b006b6384bc4545)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b006b6384bc4545)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b006b6384bc4545)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b006b6384bc4545)]
    fn reference_7b006b6384bc4545(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b006b6384bc4545"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e79adb0d7007f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E79ADB0D7007F08,
        GROUP_NAME,
        "count_pcre_csv_xls_xt_o_7e79adb0d7007f08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e79adb0d7007f08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e79adb0d7007f08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e79adb0d7007f08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e79adb0d7007f08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e79adb0d7007f08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e79adb0d7007f08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e79adb0d7007f08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e79adb0d7007f08)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e79adb0d7007f08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e79adb0d7007f08)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e79adb0d7007f08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e79adb0d7007f08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e79adb0d7007f08)]
    fn native_7e79adb0d7007f08(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e79adb0d7007f08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e79adb0d7007f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E79ADB0D7007F08,
        GROUP_NAME,
        "count_rust_csv_xls_xt_o_7e79adb0d7007f08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e79adb0d7007f08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e79adb0d7007f08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e79adb0d7007f08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e79adb0d7007f08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e79adb0d7007f08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e79adb0d7007f08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e79adb0d7007f08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e79adb0d7007f08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e79adb0d7007f08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e79adb0d7007f08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e79adb0d7007f08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e79adb0d7007f08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e79adb0d7007f08)]
    fn rust_7e79adb0d7007f08(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e79adb0d7007f08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e79adb0d7007f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E79ADB0D7007F08,
        GROUP_NAME,
        "count_rust_csv_xls_xt_o_7e79adb0d7007f08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e79adb0d7007f08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e79adb0d7007f08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e79adb0d7007f08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e79adb0d7007f08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e79adb0d7007f08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e79adb0d7007f08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e79adb0d7007f08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e79adb0d7007f08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e79adb0d7007f08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e79adb0d7007f08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e79adb0d7007f08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e79adb0d7007f08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e79adb0d7007f08)]
    fn reference_7e79adb0d7007f08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e79adb0d7007f08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62f130eb1d6c6603(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_62F130EB1D6C6603, GROUP_NAME, "count_pcre_n_n_62f130eb1d6c6603")]
    #[bench::empty(args = (0usize), setup = setup_native_62f130eb1d6c6603)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62f130eb1d6c6603)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62f130eb1d6c6603)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62f130eb1d6c6603)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62f130eb1d6c6603)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62f130eb1d6c6603)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62f130eb1d6c6603)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62f130eb1d6c6603)]
    #[bench::space_run(args = (8usize), setup = setup_native_62f130eb1d6c6603)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62f130eb1d6c6603)]
    #[bench::alternating(args = (10usize), setup = setup_native_62f130eb1d6c6603)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62f130eb1d6c6603)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62f130eb1d6c6603)]
    fn native_62f130eb1d6c6603(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62f130eb1d6c6603"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62f130eb1d6c6603(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_62F130EB1D6C6603, GROUP_NAME, "count_rust_n_n_62f130eb1d6c6603")]
    #[bench::empty(args = (0usize), setup = setup_rust_62f130eb1d6c6603)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62f130eb1d6c6603)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62f130eb1d6c6603)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62f130eb1d6c6603)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62f130eb1d6c6603)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62f130eb1d6c6603)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62f130eb1d6c6603)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62f130eb1d6c6603)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62f130eb1d6c6603)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62f130eb1d6c6603)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62f130eb1d6c6603)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62f130eb1d6c6603)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62f130eb1d6c6603)]
    fn rust_62f130eb1d6c6603(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62f130eb1d6c6603"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62f130eb1d6c6603(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62F130EB1D6C6603,
        GROUP_NAME,
        "count_rust_n_n_62f130eb1d6c6603"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62f130eb1d6c6603)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62f130eb1d6c6603)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62f130eb1d6c6603)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62f130eb1d6c6603)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62f130eb1d6c6603)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62f130eb1d6c6603)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62f130eb1d6c6603)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62f130eb1d6c6603)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62f130eb1d6c6603)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62f130eb1d6c6603)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62f130eb1d6c6603)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62f130eb1d6c6603)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62f130eb1d6c6603)]
    fn reference_62f130eb1d6c6603(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62f130eb1d6c6603"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5797d782b6f2ed57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5797D782B6F2ED57,
        GROUP_NAME,
        "count_pcre_manifests_plugins_lib_rb_5797d782b6f2ed57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5797d782b6f2ed57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5797d782b6f2ed57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5797d782b6f2ed57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5797d782b6f2ed57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5797d782b6f2ed57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5797d782b6f2ed57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5797d782b6f2ed57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5797d782b6f2ed57)]
    #[bench::space_run(args = (8usize), setup = setup_native_5797d782b6f2ed57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5797d782b6f2ed57)]
    #[bench::alternating(args = (10usize), setup = setup_native_5797d782b6f2ed57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5797d782b6f2ed57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5797d782b6f2ed57)]
    fn native_5797d782b6f2ed57(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5797d782b6f2ed57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5797d782b6f2ed57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5797D782B6F2ED57,
        GROUP_NAME,
        "count_rust_manifests_plugins_lib_rb_5797d782b6f2ed57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5797d782b6f2ed57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5797d782b6f2ed57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5797d782b6f2ed57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5797d782b6f2ed57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5797d782b6f2ed57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5797d782b6f2ed57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5797d782b6f2ed57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5797d782b6f2ed57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5797d782b6f2ed57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5797d782b6f2ed57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5797d782b6f2ed57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5797d782b6f2ed57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5797d782b6f2ed57)]
    fn rust_5797d782b6f2ed57(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5797d782b6f2ed57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5797d782b6f2ed57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5797D782B6F2ED57,
        GROUP_NAME,
        "count_rust_manifests_plugins_lib_rb_5797d782b6f2ed57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5797d782b6f2ed57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5797d782b6f2ed57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5797d782b6f2ed57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5797d782b6f2ed57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5797d782b6f2ed57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5797d782b6f2ed57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5797d782b6f2ed57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5797d782b6f2ed57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5797d782b6f2ed57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5797d782b6f2ed57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5797d782b6f2ed57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5797d782b6f2ed57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5797d782b6f2ed57)]
    fn reference_5797d782b6f2ed57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5797d782b6f2ed57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad322f069fd7c8f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD322F069FD7C8F7,
        GROUP_NAME,
        "count_rust_n_n_data_end_ad322f069fd7c8f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad322f069fd7c8f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad322f069fd7c8f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad322f069fd7c8f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad322f069fd7c8f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad322f069fd7c8f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad322f069fd7c8f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad322f069fd7c8f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad322f069fd7c8f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad322f069fd7c8f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad322f069fd7c8f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad322f069fd7c8f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad322f069fd7c8f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad322f069fd7c8f7)]
    fn rust_ad322f069fd7c8f7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad322f069fd7c8f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad322f069fd7c8f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD322F069FD7C8F7,
        GROUP_NAME,
        "count_rust_n_n_data_end_ad322f069fd7c8f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad322f069fd7c8f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad322f069fd7c8f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad322f069fd7c8f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad322f069fd7c8f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad322f069fd7c8f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad322f069fd7c8f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad322f069fd7c8f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad322f069fd7c8f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad322f069fd7c8f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad322f069fd7c8f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad322f069fd7c8f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad322f069fd7c8f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad322f069fd7c8f7)]
    fn reference_ad322f069fd7c8f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad322f069fd7c8f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_12cb1d302259355a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_12CB1D302259355A,
        GROUP_NAME,
        "count_pcre_chrome_d_d_d_12cb1d302259355a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_12cb1d302259355a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_12cb1d302259355a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_12cb1d302259355a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_12cb1d302259355a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_12cb1d302259355a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_12cb1d302259355a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_12cb1d302259355a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_12cb1d302259355a)]
    #[bench::space_run(args = (8usize), setup = setup_native_12cb1d302259355a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_12cb1d302259355a)]
    #[bench::alternating(args = (10usize), setup = setup_native_12cb1d302259355a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_12cb1d302259355a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_12cb1d302259355a)]
    fn native_12cb1d302259355a(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_12cb1d302259355a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12cb1d302259355a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12CB1D302259355A,
        GROUP_NAME,
        "count_rust_chrome_d_d_d_12cb1d302259355a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12cb1d302259355a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12cb1d302259355a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12cb1d302259355a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12cb1d302259355a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12cb1d302259355a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12cb1d302259355a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12cb1d302259355a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12cb1d302259355a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12cb1d302259355a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12cb1d302259355a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12cb1d302259355a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12cb1d302259355a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12cb1d302259355a)]
    fn rust_12cb1d302259355a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12cb1d302259355a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12cb1d302259355a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12CB1D302259355A,
        GROUP_NAME,
        "count_rust_chrome_d_d_d_12cb1d302259355a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12cb1d302259355a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12cb1d302259355a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12cb1d302259355a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12cb1d302259355a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12cb1d302259355a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12cb1d302259355a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12cb1d302259355a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12cb1d302259355a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12cb1d302259355a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12cb1d302259355a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12cb1d302259355a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12cb1d302259355a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12cb1d302259355a)]
    fn reference_12cb1d302259355a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12cb1d302259355a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_16a06524dc473c31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_16A06524DC473C31,
        GROUP_NAME,
        "count_pcre_whale_d_d_d_16a06524dc473c31"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_16a06524dc473c31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_16a06524dc473c31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_16a06524dc473c31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_16a06524dc473c31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_16a06524dc473c31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_16a06524dc473c31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_16a06524dc473c31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_16a06524dc473c31)]
    #[bench::space_run(args = (8usize), setup = setup_native_16a06524dc473c31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_16a06524dc473c31)]
    #[bench::alternating(args = (10usize), setup = setup_native_16a06524dc473c31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_16a06524dc473c31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_16a06524dc473c31)]
    fn native_16a06524dc473c31(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_16a06524dc473c31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16a06524dc473c31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16A06524DC473C31,
        GROUP_NAME,
        "count_rust_whale_d_d_d_16a06524dc473c31"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16a06524dc473c31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16a06524dc473c31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16a06524dc473c31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16a06524dc473c31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16a06524dc473c31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16a06524dc473c31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16a06524dc473c31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16a06524dc473c31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16a06524dc473c31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16a06524dc473c31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16a06524dc473c31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16a06524dc473c31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16a06524dc473c31)]
    fn rust_16a06524dc473c31(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16a06524dc473c31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16a06524dc473c31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16A06524DC473C31,
        GROUP_NAME,
        "count_rust_whale_d_d_d_16a06524dc473c31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16a06524dc473c31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16a06524dc473c31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16a06524dc473c31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16a06524dc473c31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16a06524dc473c31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16a06524dc473c31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16a06524dc473c31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16a06524dc473c31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16a06524dc473c31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16a06524dc473c31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16a06524dc473c31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16a06524dc473c31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16a06524dc473c31)]
    fn reference_16a06524dc473c31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16a06524dc473c31"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54ca467acf0eae46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54CA467ACF0EAE46,
        GROUP_NAME,
        "count_pcre_firefox_d_d_d_54ca467acf0eae46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54ca467acf0eae46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54ca467acf0eae46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54ca467acf0eae46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54ca467acf0eae46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54ca467acf0eae46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54ca467acf0eae46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54ca467acf0eae46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54ca467acf0eae46)]
    #[bench::space_run(args = (8usize), setup = setup_native_54ca467acf0eae46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54ca467acf0eae46)]
    #[bench::alternating(args = (10usize), setup = setup_native_54ca467acf0eae46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54ca467acf0eae46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54ca467acf0eae46)]
    fn native_54ca467acf0eae46(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54ca467acf0eae46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54ca467acf0eae46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54CA467ACF0EAE46,
        GROUP_NAME,
        "count_rust_firefox_d_d_d_54ca467acf0eae46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54ca467acf0eae46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54ca467acf0eae46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54ca467acf0eae46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54ca467acf0eae46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54ca467acf0eae46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54ca467acf0eae46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54ca467acf0eae46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54ca467acf0eae46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54ca467acf0eae46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54ca467acf0eae46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54ca467acf0eae46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54ca467acf0eae46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54ca467acf0eae46)]
    fn rust_54ca467acf0eae46(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54ca467acf0eae46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54ca467acf0eae46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54CA467ACF0EAE46,
        GROUP_NAME,
        "count_rust_firefox_d_d_d_54ca467acf0eae46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54ca467acf0eae46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54ca467acf0eae46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54ca467acf0eae46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54ca467acf0eae46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54ca467acf0eae46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54ca467acf0eae46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54ca467acf0eae46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54ca467acf0eae46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54ca467acf0eae46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54ca467acf0eae46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54ca467acf0eae46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54ca467acf0eae46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54ca467acf0eae46)]
    fn reference_54ca467acf0eae46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54ca467acf0eae46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_830c23e50608e187(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_830C23E50608E187,
        GROUP_NAME,
        "count_pcre_a_za_z_830c23e50608e187"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_830c23e50608e187)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_830c23e50608e187)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_830c23e50608e187)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_830c23e50608e187)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_830c23e50608e187)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_830c23e50608e187)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_830c23e50608e187)]
    #[bench::zero_run(args = (7usize), setup = setup_native_830c23e50608e187)]
    #[bench::space_run(args = (8usize), setup = setup_native_830c23e50608e187)]
    #[bench::newline_run(args = (9usize), setup = setup_native_830c23e50608e187)]
    #[bench::alternating(args = (10usize), setup = setup_native_830c23e50608e187)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_830c23e50608e187)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_830c23e50608e187)]
    fn native_830c23e50608e187(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_830c23e50608e187"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_830c23e50608e187(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_830C23E50608E187,
        GROUP_NAME,
        "count_rust_a_za_z_830c23e50608e187"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_830c23e50608e187)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_830c23e50608e187)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_830c23e50608e187)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_830c23e50608e187)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_830c23e50608e187)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_830c23e50608e187)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_830c23e50608e187)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_830c23e50608e187)]
    #[bench::space_run(args = (8usize), setup = setup_rust_830c23e50608e187)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_830c23e50608e187)]
    #[bench::alternating(args = (10usize), setup = setup_rust_830c23e50608e187)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_830c23e50608e187)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_830c23e50608e187)]
    fn rust_830c23e50608e187(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_830c23e50608e187"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_830c23e50608e187(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_830C23E50608E187,
        GROUP_NAME,
        "count_rust_a_za_z_830c23e50608e187"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_830c23e50608e187)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_830c23e50608e187)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_830c23e50608e187)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_830c23e50608e187)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_830c23e50608e187)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_830c23e50608e187)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_830c23e50608e187)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_830c23e50608e187)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_830c23e50608e187)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_830c23e50608e187)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_830c23e50608e187)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_830c23e50608e187)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_830c23e50608e187)]
    fn reference_830c23e50608e187(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_830c23e50608e187"
        );
        std::hint::black_box(result)
    }
    fn setup_native_39982b38613af2d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_39982B38613AF2D6,
        GROUP_NAME,
        "count_pcre_a_za_z_d_39982b38613af2d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_39982b38613af2d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_39982b38613af2d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_39982b38613af2d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_39982b38613af2d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_39982b38613af2d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_39982b38613af2d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_39982b38613af2d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_39982b38613af2d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_39982b38613af2d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_39982b38613af2d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_39982b38613af2d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_39982b38613af2d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_39982b38613af2d6)]
    fn native_39982b38613af2d6(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_39982b38613af2d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39982b38613af2d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39982B38613AF2D6,
        GROUP_NAME,
        "count_rust_a_za_z_d_39982b38613af2d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39982b38613af2d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39982b38613af2d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39982b38613af2d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39982b38613af2d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39982b38613af2d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39982b38613af2d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39982b38613af2d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39982b38613af2d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39982b38613af2d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39982b38613af2d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39982b38613af2d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39982b38613af2d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39982b38613af2d6)]
    fn rust_39982b38613af2d6(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39982b38613af2d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39982b38613af2d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39982B38613AF2D6,
        GROUP_NAME,
        "count_rust_a_za_z_d_39982b38613af2d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39982b38613af2d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39982b38613af2d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39982b38613af2d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39982b38613af2d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39982b38613af2d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39982b38613af2d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39982b38613af2d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39982b38613af2d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39982b38613af2d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39982b38613af2d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39982b38613af2d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39982b38613af2d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39982b38613af2d6)]
    fn reference_39982b38613af2d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39982b38613af2d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cfa0899686a78a79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CFA0899686A78A79,
        GROUP_NAME,
        "count_pcre_template_php_templatewrapper_cfa0899686a78a79"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cfa0899686a78a79)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cfa0899686a78a79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cfa0899686a78a79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cfa0899686a78a79)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cfa0899686a78a79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cfa0899686a78a79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cfa0899686a78a79)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cfa0899686a78a79)]
    #[bench::space_run(args = (8usize), setup = setup_native_cfa0899686a78a79)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cfa0899686a78a79)]
    #[bench::alternating(args = (10usize), setup = setup_native_cfa0899686a78a79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cfa0899686a78a79)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cfa0899686a78a79)]
    fn native_cfa0899686a78a79(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cfa0899686a78a79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cfa0899686a78a79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFA0899686A78A79,
        GROUP_NAME,
        "count_rust_template_php_templatewrapper_cfa0899686a78a79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cfa0899686a78a79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cfa0899686a78a79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cfa0899686a78a79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cfa0899686a78a79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cfa0899686a78a79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cfa0899686a78a79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cfa0899686a78a79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cfa0899686a78a79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cfa0899686a78a79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cfa0899686a78a79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cfa0899686a78a79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cfa0899686a78a79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cfa0899686a78a79)]
    fn rust_cfa0899686a78a79(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cfa0899686a78a79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfa0899686a78a79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFA0899686A78A79,
        GROUP_NAME,
        "count_rust_template_php_templatewrapper_cfa0899686a78a79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfa0899686a78a79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfa0899686a78a79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfa0899686a78a79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfa0899686a78a79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfa0899686a78a79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfa0899686a78a79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfa0899686a78a79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfa0899686a78a79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfa0899686a78a79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfa0899686a78a79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfa0899686a78a79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfa0899686a78a79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfa0899686a78a79)]
    fn reference_cfa0899686a78a79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfa0899686a78a79"
        );
        std::hint::black_box(result)
    }
    fn setup_native_85a094c559cfdfa4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_85A094C559CFDFA4,
        GROUP_NAME,
        "count_pcre_n_cut_b_n_85a094c559cfdfa4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_85a094c559cfdfa4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_85a094c559cfdfa4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_85a094c559cfdfa4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_85a094c559cfdfa4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_85a094c559cfdfa4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_85a094c559cfdfa4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_85a094c559cfdfa4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_85a094c559cfdfa4)]
    #[bench::space_run(args = (8usize), setup = setup_native_85a094c559cfdfa4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_85a094c559cfdfa4)]
    #[bench::alternating(args = (10usize), setup = setup_native_85a094c559cfdfa4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_85a094c559cfdfa4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_85a094c559cfdfa4)]
    fn native_85a094c559cfdfa4(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_85a094c559cfdfa4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85a094c559cfdfa4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85A094C559CFDFA4,
        GROUP_NAME,
        "count_rust_n_cut_b_n_85a094c559cfdfa4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85a094c559cfdfa4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85a094c559cfdfa4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85a094c559cfdfa4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85a094c559cfdfa4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85a094c559cfdfa4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85a094c559cfdfa4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85a094c559cfdfa4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85a094c559cfdfa4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85a094c559cfdfa4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85a094c559cfdfa4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85a094c559cfdfa4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85a094c559cfdfa4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85a094c559cfdfa4)]
    fn rust_85a094c559cfdfa4(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85a094c559cfdfa4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85a094c559cfdfa4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85A094C559CFDFA4,
        GROUP_NAME,
        "count_rust_n_cut_b_n_85a094c559cfdfa4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85a094c559cfdfa4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85a094c559cfdfa4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85a094c559cfdfa4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85a094c559cfdfa4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85a094c559cfdfa4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85a094c559cfdfa4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85a094c559cfdfa4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85a094c559cfdfa4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85a094c559cfdfa4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85a094c559cfdfa4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85a094c559cfdfa4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85a094c559cfdfa4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85a094c559cfdfa4)]
    fn reference_85a094c559cfdfa4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85a094c559cfdfa4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b879c123cf5adad7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B879C123CF5ADAD7,
        GROUP_NAME,
        "count_pcre_pattern_b879c123cf5adad7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b879c123cf5adad7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b879c123cf5adad7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b879c123cf5adad7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b879c123cf5adad7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b879c123cf5adad7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b879c123cf5adad7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b879c123cf5adad7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b879c123cf5adad7)]
    #[bench::space_run(args = (8usize), setup = setup_native_b879c123cf5adad7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b879c123cf5adad7)]
    #[bench::alternating(args = (10usize), setup = setup_native_b879c123cf5adad7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b879c123cf5adad7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b879c123cf5adad7)]
    fn native_b879c123cf5adad7(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b879c123cf5adad7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b879c123cf5adad7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B879C123CF5ADAD7,
        GROUP_NAME,
        "count_rust_pattern_b879c123cf5adad7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b879c123cf5adad7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b879c123cf5adad7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b879c123cf5adad7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b879c123cf5adad7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b879c123cf5adad7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b879c123cf5adad7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b879c123cf5adad7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b879c123cf5adad7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b879c123cf5adad7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b879c123cf5adad7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b879c123cf5adad7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b879c123cf5adad7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b879c123cf5adad7)]
    fn rust_b879c123cf5adad7(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b879c123cf5adad7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b879c123cf5adad7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B879C123CF5ADAD7,
        GROUP_NAME,
        "count_rust_pattern_b879c123cf5adad7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b879c123cf5adad7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b879c123cf5adad7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b879c123cf5adad7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b879c123cf5adad7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b879c123cf5adad7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b879c123cf5adad7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b879c123cf5adad7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b879c123cf5adad7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b879c123cf5adad7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b879c123cf5adad7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b879c123cf5adad7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b879c123cf5adad7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b879c123cf5adad7)]
    fn reference_b879c123cf5adad7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b879c123cf5adad7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aed131bc0c3035cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AED131BC0C3035CC,
        GROUP_NAME,
        "count_pcre_s_www_s_a_aed131bc0c3035cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aed131bc0c3035cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aed131bc0c3035cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aed131bc0c3035cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aed131bc0c3035cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aed131bc0c3035cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aed131bc0c3035cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aed131bc0c3035cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aed131bc0c3035cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_aed131bc0c3035cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aed131bc0c3035cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_aed131bc0c3035cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aed131bc0c3035cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aed131bc0c3035cc)]
    fn native_aed131bc0c3035cc(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aed131bc0c3035cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aed131bc0c3035cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AED131BC0C3035CC,
        GROUP_NAME,
        "count_rust_s_www_s_a_aed131bc0c3035cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aed131bc0c3035cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aed131bc0c3035cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aed131bc0c3035cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aed131bc0c3035cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aed131bc0c3035cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aed131bc0c3035cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aed131bc0c3035cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aed131bc0c3035cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aed131bc0c3035cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aed131bc0c3035cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aed131bc0c3035cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aed131bc0c3035cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aed131bc0c3035cc)]
    fn rust_aed131bc0c3035cc(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aed131bc0c3035cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aed131bc0c3035cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AED131BC0C3035CC,
        GROUP_NAME,
        "count_rust_s_www_s_a_aed131bc0c3035cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aed131bc0c3035cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aed131bc0c3035cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aed131bc0c3035cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aed131bc0c3035cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aed131bc0c3035cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aed131bc0c3035cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aed131bc0c3035cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aed131bc0c3035cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aed131bc0c3035cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aed131bc0c3035cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aed131bc0c3035cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aed131bc0c3035cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aed131bc0c3035cc)]
    fn reference_aed131bc0c3035cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aed131bc0c3035cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5934c563a4292501(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5934C563A4292501,
        GROUP_NAME,
        "count_pcre_pattern_5934c563a4292501"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5934c563a4292501)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5934c563a4292501)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5934c563a4292501)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5934c563a4292501)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5934c563a4292501)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5934c563a4292501)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5934c563a4292501)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5934c563a4292501)]
    #[bench::space_run(args = (8usize), setup = setup_native_5934c563a4292501)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5934c563a4292501)]
    #[bench::alternating(args = (10usize), setup = setup_native_5934c563a4292501)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5934c563a4292501)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5934c563a4292501)]
    fn native_5934c563a4292501(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5934c563a4292501"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5934c563a4292501(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5934C563A4292501,
        GROUP_NAME,
        "count_rust_pattern_5934c563a4292501"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5934c563a4292501)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5934c563a4292501)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5934c563a4292501)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5934c563a4292501)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5934c563a4292501)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5934c563a4292501)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5934c563a4292501)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5934c563a4292501)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5934c563a4292501)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5934c563a4292501)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5934c563a4292501)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5934c563a4292501)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5934c563a4292501)]
    fn rust_5934c563a4292501(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5934c563a4292501"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5934c563a4292501(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5934C563A4292501,
        GROUP_NAME,
        "count_rust_pattern_5934c563a4292501"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5934c563a4292501)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5934c563a4292501)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5934c563a4292501)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5934c563a4292501)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5934c563a4292501)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5934c563a4292501)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5934c563a4292501)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5934c563a4292501)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5934c563a4292501)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5934c563a4292501)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5934c563a4292501)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5934c563a4292501)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5934c563a4292501)]
    fn reference_5934c563a4292501(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5934c563a4292501"
        );
        std::hint::black_box(result)
    }
    fn setup_native_87c5b51127fea98d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_87C5B51127FEA98D,
        GROUP_NAME,
        "count_pcre_s_https_87c5b51127fea98d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_87c5b51127fea98d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_87c5b51127fea98d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_87c5b51127fea98d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_87c5b51127fea98d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_87c5b51127fea98d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_87c5b51127fea98d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_87c5b51127fea98d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_87c5b51127fea98d)]
    #[bench::space_run(args = (8usize), setup = setup_native_87c5b51127fea98d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_87c5b51127fea98d)]
    #[bench::alternating(args = (10usize), setup = setup_native_87c5b51127fea98d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_87c5b51127fea98d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_87c5b51127fea98d)]
    fn native_87c5b51127fea98d(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_87c5b51127fea98d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87c5b51127fea98d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87C5B51127FEA98D,
        GROUP_NAME,
        "count_rust_s_https_87c5b51127fea98d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87c5b51127fea98d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87c5b51127fea98d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87c5b51127fea98d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87c5b51127fea98d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87c5b51127fea98d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87c5b51127fea98d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87c5b51127fea98d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87c5b51127fea98d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87c5b51127fea98d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87c5b51127fea98d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87c5b51127fea98d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87c5b51127fea98d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87c5b51127fea98d)]
    fn rust_87c5b51127fea98d(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87c5b51127fea98d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87c5b51127fea98d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87C5B51127FEA98D,
        GROUP_NAME,
        "count_rust_s_https_87c5b51127fea98d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87c5b51127fea98d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87c5b51127fea98d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87c5b51127fea98d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87c5b51127fea98d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87c5b51127fea98d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87c5b51127fea98d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87c5b51127fea98d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87c5b51127fea98d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87c5b51127fea98d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87c5b51127fea98d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87c5b51127fea98d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87c5b51127fea98d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87c5b51127fea98d)]
    fn reference_87c5b51127fea98d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87c5b51127fea98d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_21b12f3f5c631f58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_21B12F3F5C631F58,
        GROUP_NAME,
        "count_pcre_i_s_rem_s_21b12f3f5c631f58"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_21b12f3f5c631f58)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_21b12f3f5c631f58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_21b12f3f5c631f58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_21b12f3f5c631f58)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_21b12f3f5c631f58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_21b12f3f5c631f58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_21b12f3f5c631f58)]
    #[bench::zero_run(args = (7usize), setup = setup_native_21b12f3f5c631f58)]
    #[bench::space_run(args = (8usize), setup = setup_native_21b12f3f5c631f58)]
    #[bench::newline_run(args = (9usize), setup = setup_native_21b12f3f5c631f58)]
    #[bench::alternating(args = (10usize), setup = setup_native_21b12f3f5c631f58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_21b12f3f5c631f58)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_21b12f3f5c631f58)]
    fn native_21b12f3f5c631f58(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_21b12f3f5c631f58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21b12f3f5c631f58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21B12F3F5C631F58,
        GROUP_NAME,
        "count_rust_i_s_rem_s_21b12f3f5c631f58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21b12f3f5c631f58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21b12f3f5c631f58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21b12f3f5c631f58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21b12f3f5c631f58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21b12f3f5c631f58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21b12f3f5c631f58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21b12f3f5c631f58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21b12f3f5c631f58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21b12f3f5c631f58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21b12f3f5c631f58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21b12f3f5c631f58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21b12f3f5c631f58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21b12f3f5c631f58)]
    fn rust_21b12f3f5c631f58(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21b12f3f5c631f58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21b12f3f5c631f58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21B12F3F5C631F58,
        GROUP_NAME,
        "count_rust_i_s_rem_s_21b12f3f5c631f58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21b12f3f5c631f58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21b12f3f5c631f58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21b12f3f5c631f58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21b12f3f5c631f58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21b12f3f5c631f58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21b12f3f5c631f58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21b12f3f5c631f58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21b12f3f5c631f58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21b12f3f5c631f58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21b12f3f5c631f58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21b12f3f5c631f58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21b12f3f5c631f58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21b12f3f5c631f58)]
    fn reference_21b12f3f5c631f58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21b12f3f5c631f58"
        );
        std::hint::black_box(result)
    }
    fn setup_native_95c551302d4c6eee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_95C551302D4C6EEE,
        GROUP_NAME,
        "count_pcre_d_b_alpha_beta_95c551302d4c6eee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_95c551302d4c6eee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_95c551302d4c6eee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_95c551302d4c6eee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_95c551302d4c6eee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_95c551302d4c6eee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_95c551302d4c6eee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_95c551302d4c6eee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_95c551302d4c6eee)]
    #[bench::space_run(args = (8usize), setup = setup_native_95c551302d4c6eee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_95c551302d4c6eee)]
    #[bench::alternating(args = (10usize), setup = setup_native_95c551302d4c6eee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_95c551302d4c6eee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_95c551302d4c6eee)]
    fn native_95c551302d4c6eee(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_95c551302d4c6eee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95c551302d4c6eee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95C551302D4C6EEE,
        GROUP_NAME,
        "count_rust_d_b_alpha_beta_95c551302d4c6eee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95c551302d4c6eee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95c551302d4c6eee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95c551302d4c6eee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95c551302d4c6eee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95c551302d4c6eee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95c551302d4c6eee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95c551302d4c6eee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95c551302d4c6eee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95c551302d4c6eee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95c551302d4c6eee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95c551302d4c6eee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95c551302d4c6eee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95c551302d4c6eee)]
    fn rust_95c551302d4c6eee(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95c551302d4c6eee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95c551302d4c6eee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95C551302D4C6EEE,
        GROUP_NAME,
        "count_rust_d_b_alpha_beta_95c551302d4c6eee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95c551302d4c6eee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95c551302d4c6eee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95c551302d4c6eee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95c551302d4c6eee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95c551302d4c6eee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95c551302d4c6eee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95c551302d4c6eee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95c551302d4c6eee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95c551302d4c6eee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95c551302d4c6eee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95c551302d4c6eee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95c551302d4c6eee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95c551302d4c6eee)]
    fn reference_95c551302d4c6eee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95c551302d4c6eee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dbeba58da4a99fd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DBEBA58DA4A99FD4,
        GROUP_NAME,
        "count_pcre_is_not_not_w_dbeba58da4a99fd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dbeba58da4a99fd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dbeba58da4a99fd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dbeba58da4a99fd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dbeba58da4a99fd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dbeba58da4a99fd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dbeba58da4a99fd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dbeba58da4a99fd4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dbeba58da4a99fd4)]
    #[bench::space_run(args = (8usize), setup = setup_native_dbeba58da4a99fd4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dbeba58da4a99fd4)]
    #[bench::alternating(args = (10usize), setup = setup_native_dbeba58da4a99fd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dbeba58da4a99fd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dbeba58da4a99fd4)]
    fn native_dbeba58da4a99fd4(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dbeba58da4a99fd4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbeba58da4a99fd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBEBA58DA4A99FD4,
        GROUP_NAME,
        "count_rust_is_not_not_w_dbeba58da4a99fd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbeba58da4a99fd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbeba58da4a99fd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbeba58da4a99fd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbeba58da4a99fd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbeba58da4a99fd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbeba58da4a99fd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbeba58da4a99fd4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbeba58da4a99fd4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbeba58da4a99fd4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbeba58da4a99fd4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbeba58da4a99fd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbeba58da4a99fd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbeba58da4a99fd4)]
    fn rust_dbeba58da4a99fd4(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbeba58da4a99fd4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbeba58da4a99fd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBEBA58DA4A99FD4,
        GROUP_NAME,
        "count_rust_is_not_not_w_dbeba58da4a99fd4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbeba58da4a99fd4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbeba58da4a99fd4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbeba58da4a99fd4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbeba58da4a99fd4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbeba58da4a99fd4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbeba58da4a99fd4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbeba58da4a99fd4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbeba58da4a99fd4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbeba58da4a99fd4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbeba58da4a99fd4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbeba58da4a99fd4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbeba58da4a99fd4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbeba58da4a99fd4)]
    fn reference_dbeba58da4a99fd4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbeba58da4a99fd4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_543bdcaaebaf14aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_543BDCAAEBAF14AA,
        GROUP_NAME,
        "count_pcre_x86_64_aarch64_d_543bdcaaebaf14aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_543bdcaaebaf14aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_543bdcaaebaf14aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_543bdcaaebaf14aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_543bdcaaebaf14aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_543bdcaaebaf14aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_543bdcaaebaf14aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_543bdcaaebaf14aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_543bdcaaebaf14aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_543bdcaaebaf14aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_543bdcaaebaf14aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_543bdcaaebaf14aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_543bdcaaebaf14aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_543bdcaaebaf14aa)]
    fn native_543bdcaaebaf14aa(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_543bdcaaebaf14aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_543bdcaaebaf14aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_543BDCAAEBAF14AA,
        GROUP_NAME,
        "count_rust_x86_64_aarch64_d_543bdcaaebaf14aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_543bdcaaebaf14aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_543bdcaaebaf14aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_543bdcaaebaf14aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_543bdcaaebaf14aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_543bdcaaebaf14aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_543bdcaaebaf14aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_543bdcaaebaf14aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_543bdcaaebaf14aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_543bdcaaebaf14aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_543bdcaaebaf14aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_543bdcaaebaf14aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_543bdcaaebaf14aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_543bdcaaebaf14aa)]
    fn rust_543bdcaaebaf14aa(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_543bdcaaebaf14aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_543bdcaaebaf14aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_543BDCAAEBAF14AA,
        GROUP_NAME,
        "count_rust_x86_64_aarch64_d_543bdcaaebaf14aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_543bdcaaebaf14aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_543bdcaaebaf14aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_543bdcaaebaf14aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_543bdcaaebaf14aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_543bdcaaebaf14aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_543bdcaaebaf14aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_543bdcaaebaf14aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_543bdcaaebaf14aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_543bdcaaebaf14aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_543bdcaaebaf14aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_543bdcaaebaf14aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_543bdcaaebaf14aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_543bdcaaebaf14aa)]
    fn reference_543bdcaaebaf14aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_543bdcaaebaf14aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7649e13493ebbc7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7649E13493EBBC7D,
        GROUP_NAME,
        "count_pcre_constraint_unique_index_s_7649e13493ebbc7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7649e13493ebbc7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7649e13493ebbc7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7649e13493ebbc7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7649e13493ebbc7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7649e13493ebbc7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7649e13493ebbc7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7649e13493ebbc7d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7649e13493ebbc7d)]
    #[bench::space_run(args = (8usize), setup = setup_native_7649e13493ebbc7d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7649e13493ebbc7d)]
    #[bench::alternating(args = (10usize), setup = setup_native_7649e13493ebbc7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7649e13493ebbc7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7649e13493ebbc7d)]
    fn native_7649e13493ebbc7d(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7649e13493ebbc7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7649e13493ebbc7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7649E13493EBBC7D,
        GROUP_NAME,
        "count_rust_constraint_unique_index_s_7649e13493ebbc7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7649e13493ebbc7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7649e13493ebbc7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7649e13493ebbc7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7649e13493ebbc7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7649e13493ebbc7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7649e13493ebbc7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7649e13493ebbc7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7649e13493ebbc7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7649e13493ebbc7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7649e13493ebbc7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7649e13493ebbc7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7649e13493ebbc7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7649e13493ebbc7d)]
    fn rust_7649e13493ebbc7d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7649e13493ebbc7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7649e13493ebbc7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7649E13493EBBC7D,
        GROUP_NAME,
        "count_rust_constraint_unique_index_s_7649e13493ebbc7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7649e13493ebbc7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7649e13493ebbc7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7649e13493ebbc7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7649e13493ebbc7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7649e13493ebbc7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7649e13493ebbc7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7649e13493ebbc7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7649e13493ebbc7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7649e13493ebbc7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7649e13493ebbc7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7649e13493ebbc7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7649e13493ebbc7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7649e13493ebbc7d)]
    fn reference_7649e13493ebbc7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7649e13493ebbc7d"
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
                criterion::BenchmarkId::new(NATIVE_C04AE724A587AAAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c04ae724a587aaab(regime);
                    bencher.iter(|| native_c04ae724a587aaab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C04AE724A587AAAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c04ae724a587aaab(regime);
                    bencher.iter(|| rust_c04ae724a587aaab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C04AE724A587AAAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c04ae724a587aaab(regime);
                    bencher.iter(|| reference_c04ae724a587aaab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4DC25E47B292C9CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4dc25e47b292c9ca(regime);
                    bencher.iter(|| native_4dc25e47b292c9ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DC25E47B292C9CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4dc25e47b292c9ca(regime);
                    bencher.iter(|| rust_4dc25e47b292c9ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DC25E47B292C9CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4dc25e47b292c9ca(regime);
                    bencher.iter(|| reference_4dc25e47b292c9ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CCB11ACF59C7BC84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ccb11acf59c7bc84(regime);
                    bencher.iter(|| native_ccb11acf59c7bc84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCB11ACF59C7BC84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccb11acf59c7bc84(regime);
                    bencher.iter(|| rust_ccb11acf59c7bc84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCB11ACF59C7BC84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccb11acf59c7bc84(regime);
                    bencher.iter(|| reference_ccb11acf59c7bc84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7531EF06D9512E34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7531ef06d9512e34(regime);
                    bencher.iter(|| native_7531ef06d9512e34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7531EF06D9512E34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7531ef06d9512e34(regime);
                    bencher.iter(|| rust_7531ef06d9512e34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7531EF06D9512E34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7531ef06d9512e34(regime);
                    bencher.iter(|| reference_7531ef06d9512e34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2AD259FBDE97DDA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ad259fbde97dda2(regime);
                    bencher.iter(|| native_2ad259fbde97dda2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2AD259FBDE97DDA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ad259fbde97dda2(regime);
                    bencher.iter(|| rust_2ad259fbde97dda2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2AD259FBDE97DDA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ad259fbde97dda2(regime);
                    bencher.iter(|| reference_2ad259fbde97dda2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A553FEAFD6F86A2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a553feafd6f86a2e(regime);
                    bencher.iter(|| native_a553feafd6f86a2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A553FEAFD6F86A2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a553feafd6f86a2e(regime);
                    bencher.iter(|| rust_a553feafd6f86a2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A553FEAFD6F86A2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a553feafd6f86a2e(regime);
                    bencher.iter(|| reference_a553feafd6f86a2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5D372DCD847F0A26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5d372dcd847f0a26(regime);
                    bencher.iter(|| native_5d372dcd847f0a26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D372DCD847F0A26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d372dcd847f0a26(regime);
                    bencher.iter(|| rust_5d372dcd847f0a26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D372DCD847F0A26.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d372dcd847f0a26(regime);
                    bencher.iter(|| reference_5d372dcd847f0a26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BF74283A1A0A69D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bf74283a1a0a69d(regime);
                    bencher.iter(|| native_7bf74283a1a0a69d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BF74283A1A0A69D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bf74283a1a0a69d(regime);
                    bencher.iter(|| rust_7bf74283a1a0a69d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BF74283A1A0A69D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bf74283a1a0a69d(regime);
                    bencher.iter(|| reference_7bf74283a1a0a69d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18BB49436595BA01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18bb49436595ba01(regime);
                    bencher.iter(|| native_18bb49436595ba01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18BB49436595BA01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18bb49436595ba01(regime);
                    bencher.iter(|| rust_18bb49436595ba01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18BB49436595BA01.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18bb49436595ba01(regime);
                    bencher.iter(|| reference_18bb49436595ba01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E38FAB656E8DAE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e38fab656e8dae3(regime);
                    bencher.iter(|| native_1e38fab656e8dae3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E38FAB656E8DAE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e38fab656e8dae3(regime);
                    bencher.iter(|| rust_1e38fab656e8dae3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E38FAB656E8DAE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e38fab656e8dae3(regime);
                    bencher.iter(|| reference_1e38fab656e8dae3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F15DB0C9FE95BD14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f15db0c9fe95bd14(regime);
                    bencher.iter(|| native_f15db0c9fe95bd14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F15DB0C9FE95BD14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f15db0c9fe95bd14(regime);
                    bencher.iter(|| rust_f15db0c9fe95bd14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F15DB0C9FE95BD14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f15db0c9fe95bd14(regime);
                    bencher.iter(|| reference_f15db0c9fe95bd14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B006B6384BC4545.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b006b6384bc4545(regime);
                    bencher.iter(|| native_7b006b6384bc4545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B006B6384BC4545.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b006b6384bc4545(regime);
                    bencher.iter(|| rust_7b006b6384bc4545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B006B6384BC4545.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b006b6384bc4545(regime);
                    bencher.iter(|| reference_7b006b6384bc4545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E79ADB0D7007F08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e79adb0d7007f08(regime);
                    bencher.iter(|| native_7e79adb0d7007f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E79ADB0D7007F08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e79adb0d7007f08(regime);
                    bencher.iter(|| rust_7e79adb0d7007f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E79ADB0D7007F08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e79adb0d7007f08(regime);
                    bencher.iter(|| reference_7e79adb0d7007f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62F130EB1D6C6603.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62f130eb1d6c6603(regime);
                    bencher.iter(|| native_62f130eb1d6c6603(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62F130EB1D6C6603.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62f130eb1d6c6603(regime);
                    bencher.iter(|| rust_62f130eb1d6c6603(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62F130EB1D6C6603.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62f130eb1d6c6603(regime);
                    bencher.iter(|| reference_62f130eb1d6c6603(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5797D782B6F2ED57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5797d782b6f2ed57(regime);
                    bencher.iter(|| native_5797d782b6f2ed57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5797D782B6F2ED57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5797d782b6f2ed57(regime);
                    bencher.iter(|| rust_5797d782b6f2ed57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5797D782B6F2ED57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5797d782b6f2ed57(regime);
                    bencher.iter(|| reference_5797d782b6f2ed57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD322F069FD7C8F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad322f069fd7c8f7(regime);
                    bencher.iter(|| rust_ad322f069fd7c8f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD322F069FD7C8F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad322f069fd7c8f7(regime);
                    bencher.iter(|| reference_ad322f069fd7c8f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_12CB1D302259355A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_12cb1d302259355a(regime);
                    bencher.iter(|| native_12cb1d302259355a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12CB1D302259355A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12cb1d302259355a(regime);
                    bencher.iter(|| rust_12cb1d302259355a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12CB1D302259355A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12cb1d302259355a(regime);
                    bencher.iter(|| reference_12cb1d302259355a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_16A06524DC473C31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_16a06524dc473c31(regime);
                    bencher.iter(|| native_16a06524dc473c31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16A06524DC473C31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16a06524dc473c31(regime);
                    bencher.iter(|| rust_16a06524dc473c31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16A06524DC473C31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16a06524dc473c31(regime);
                    bencher.iter(|| reference_16a06524dc473c31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54CA467ACF0EAE46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54ca467acf0eae46(regime);
                    bencher.iter(|| native_54ca467acf0eae46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54CA467ACF0EAE46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54ca467acf0eae46(regime);
                    bencher.iter(|| rust_54ca467acf0eae46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54CA467ACF0EAE46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54ca467acf0eae46(regime);
                    bencher.iter(|| reference_54ca467acf0eae46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_830C23E50608E187.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_830c23e50608e187(regime);
                    bencher.iter(|| native_830c23e50608e187(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_830C23E50608E187.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_830c23e50608e187(regime);
                    bencher.iter(|| rust_830c23e50608e187(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_830C23E50608E187.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_830c23e50608e187(regime);
                    bencher.iter(|| reference_830c23e50608e187(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_39982B38613AF2D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_39982b38613af2d6(regime);
                    bencher.iter(|| native_39982b38613af2d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39982B38613AF2D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39982b38613af2d6(regime);
                    bencher.iter(|| rust_39982b38613af2d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39982B38613AF2D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39982b38613af2d6(regime);
                    bencher.iter(|| reference_39982b38613af2d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CFA0899686A78A79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cfa0899686a78a79(regime);
                    bencher.iter(|| native_cfa0899686a78a79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFA0899686A78A79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cfa0899686a78a79(regime);
                    bencher.iter(|| rust_cfa0899686a78a79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFA0899686A78A79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfa0899686a78a79(regime);
                    bencher.iter(|| reference_cfa0899686a78a79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_85A094C559CFDFA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_85a094c559cfdfa4(regime);
                    bencher.iter(|| native_85a094c559cfdfa4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85A094C559CFDFA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85a094c559cfdfa4(regime);
                    bencher.iter(|| rust_85a094c559cfdfa4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85A094C559CFDFA4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85a094c559cfdfa4(regime);
                    bencher.iter(|| reference_85a094c559cfdfa4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B879C123CF5ADAD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b879c123cf5adad7(regime);
                    bencher.iter(|| native_b879c123cf5adad7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B879C123CF5ADAD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b879c123cf5adad7(regime);
                    bencher.iter(|| rust_b879c123cf5adad7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B879C123CF5ADAD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b879c123cf5adad7(regime);
                    bencher.iter(|| reference_b879c123cf5adad7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AED131BC0C3035CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aed131bc0c3035cc(regime);
                    bencher.iter(|| native_aed131bc0c3035cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AED131BC0C3035CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aed131bc0c3035cc(regime);
                    bencher.iter(|| rust_aed131bc0c3035cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AED131BC0C3035CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aed131bc0c3035cc(regime);
                    bencher.iter(|| reference_aed131bc0c3035cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5934C563A4292501.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5934c563a4292501(regime);
                    bencher.iter(|| native_5934c563a4292501(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5934C563A4292501.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5934c563a4292501(regime);
                    bencher.iter(|| rust_5934c563a4292501(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5934C563A4292501.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5934c563a4292501(regime);
                    bencher.iter(|| reference_5934c563a4292501(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_87C5B51127FEA98D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_87c5b51127fea98d(regime);
                    bencher.iter(|| native_87c5b51127fea98d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87C5B51127FEA98D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87c5b51127fea98d(regime);
                    bencher.iter(|| rust_87c5b51127fea98d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87C5B51127FEA98D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87c5b51127fea98d(regime);
                    bencher.iter(|| reference_87c5b51127fea98d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_21B12F3F5C631F58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_21b12f3f5c631f58(regime);
                    bencher.iter(|| native_21b12f3f5c631f58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21B12F3F5C631F58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21b12f3f5c631f58(regime);
                    bencher.iter(|| rust_21b12f3f5c631f58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21B12F3F5C631F58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21b12f3f5c631f58(regime);
                    bencher.iter(|| reference_21b12f3f5c631f58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_95C551302D4C6EEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_95c551302d4c6eee(regime);
                    bencher.iter(|| native_95c551302d4c6eee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95C551302D4C6EEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95c551302d4c6eee(regime);
                    bencher.iter(|| rust_95c551302d4c6eee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95C551302D4C6EEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95c551302d4c6eee(regime);
                    bencher.iter(|| reference_95c551302d4c6eee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DBEBA58DA4A99FD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dbeba58da4a99fd4(regime);
                    bencher.iter(|| native_dbeba58da4a99fd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBEBA58DA4A99FD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbeba58da4a99fd4(regime);
                    bencher.iter(|| rust_dbeba58da4a99fd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBEBA58DA4A99FD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbeba58da4a99fd4(regime);
                    bencher.iter(|| reference_dbeba58da4a99fd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_543BDCAAEBAF14AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_543bdcaaebaf14aa(regime);
                    bencher.iter(|| native_543bdcaaebaf14aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_543BDCAAEBAF14AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_543bdcaaebaf14aa(regime);
                    bencher.iter(|| rust_543bdcaaebaf14aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_543BDCAAEBAF14AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_543bdcaaebaf14aa(regime);
                    bencher.iter(|| reference_543bdcaaebaf14aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7649E13493EBBC7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7649e13493ebbc7d(regime);
                    bencher.iter(|| native_7649e13493ebbc7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7649E13493EBBC7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7649e13493ebbc7d(regime);
                    bencher.iter(|| rust_7649e13493ebbc7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7649E13493EBBC7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7649e13493ebbc7d(regime);
                    bencher.iter(|| reference_7649e13493ebbc7d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_C04AE724A587AAAB , RUST_C04AE724A587AAAB , REFERENCE_C04AE724A587AAAB , NATIVE_4DC25E47B292C9CA , RUST_4DC25E47B292C9CA , REFERENCE_4DC25E47B292C9CA , NATIVE_CCB11ACF59C7BC84 , RUST_CCB11ACF59C7BC84 , REFERENCE_CCB11ACF59C7BC84 , NATIVE_7531EF06D9512E34 , RUST_7531EF06D9512E34 , REFERENCE_7531EF06D9512E34 , NATIVE_2AD259FBDE97DDA2 , RUST_2AD259FBDE97DDA2 , REFERENCE_2AD259FBDE97DDA2 , NATIVE_A553FEAFD6F86A2E , RUST_A553FEAFD6F86A2E , REFERENCE_A553FEAFD6F86A2E , NATIVE_5D372DCD847F0A26 , RUST_5D372DCD847F0A26 , REFERENCE_5D372DCD847F0A26 , NATIVE_7BF74283A1A0A69D , RUST_7BF74283A1A0A69D , REFERENCE_7BF74283A1A0A69D , NATIVE_18BB49436595BA01 , RUST_18BB49436595BA01 , REFERENCE_18BB49436595BA01 , NATIVE_1E38FAB656E8DAE3 , RUST_1E38FAB656E8DAE3 , REFERENCE_1E38FAB656E8DAE3 , NATIVE_F15DB0C9FE95BD14 , RUST_F15DB0C9FE95BD14 , REFERENCE_F15DB0C9FE95BD14 , NATIVE_7B006B6384BC4545 , RUST_7B006B6384BC4545 , REFERENCE_7B006B6384BC4545 , NATIVE_7E79ADB0D7007F08 , RUST_7E79ADB0D7007F08 , REFERENCE_7E79ADB0D7007F08 , NATIVE_62F130EB1D6C6603 , RUST_62F130EB1D6C6603 , REFERENCE_62F130EB1D6C6603 , NATIVE_5797D782B6F2ED57 , RUST_5797D782B6F2ED57 , REFERENCE_5797D782B6F2ED57 , RUST_AD322F069FD7C8F7 , REFERENCE_AD322F069FD7C8F7 , NATIVE_12CB1D302259355A , RUST_12CB1D302259355A , REFERENCE_12CB1D302259355A , NATIVE_16A06524DC473C31 , RUST_16A06524DC473C31 , REFERENCE_16A06524DC473C31 , NATIVE_54CA467ACF0EAE46 , RUST_54CA467ACF0EAE46 , REFERENCE_54CA467ACF0EAE46 , NATIVE_830C23E50608E187 , RUST_830C23E50608E187 , REFERENCE_830C23E50608E187 , NATIVE_39982B38613AF2D6 , RUST_39982B38613AF2D6 , REFERENCE_39982B38613AF2D6 , NATIVE_CFA0899686A78A79 , RUST_CFA0899686A78A79 , REFERENCE_CFA0899686A78A79 , NATIVE_85A094C559CFDFA4 , RUST_85A094C559CFDFA4 , REFERENCE_85A094C559CFDFA4 , NATIVE_B879C123CF5ADAD7 , RUST_B879C123CF5ADAD7 , REFERENCE_B879C123CF5ADAD7 , NATIVE_AED131BC0C3035CC , RUST_AED131BC0C3035CC , REFERENCE_AED131BC0C3035CC , NATIVE_5934C563A4292501 , RUST_5934C563A4292501 , REFERENCE_5934C563A4292501 , NATIVE_87C5B51127FEA98D , RUST_87C5B51127FEA98D , REFERENCE_87C5B51127FEA98D , NATIVE_21B12F3F5C631F58 , RUST_21B12F3F5C631F58 , REFERENCE_21B12F3F5C631F58 , NATIVE_95C551302D4C6EEE , RUST_95C551302D4C6EEE , REFERENCE_95C551302D4C6EEE , NATIVE_DBEBA58DA4A99FD4 , RUST_DBEBA58DA4A99FD4 , REFERENCE_DBEBA58DA4A99FD4 , NATIVE_543BDCAAEBAF14AA , RUST_543BDCAAEBAF14AA , REFERENCE_543BDCAAEBAF14AA , NATIVE_7649E13493EBBC7D , RUST_7649E13493EBBC7D , REFERENCE_7649E13493EBBC7D] , } , } ,);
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
