//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_000";
regexity::regex!(Native0, "((<a[^<]+>)([^<\\a>]*?)</a>)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "((<a[^<]+>)([^<\\a>]*?)</a>)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([Bb]ugs?\\s*\\#?\\s*(\\d+))", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([Bb]ugs?\\s*\\#?\\s*(\\d+))", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([°'\"]+[NESW])", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([°'\"]+[NESW])", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(.+[0-9]{2}:[0-9]{2}:[0-9]{2}\\s[0-9]{4}\\s.[0-9]{4}:)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(.+[0-9]{2}:[0-9]{2}:[0-9]{2}\\s[0-9]{4}\\s.[0-9]{4}:)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "([\\w\\.\\-\\+]+@[a-z0-9\\-]+\\.[a-z0-9\\-\\.]+[^[:punct:]\\s])",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "([\\w\\.\\-\\+]+@[a-z0-9\\-]+\\.[a-z0-9\\-\\.]+[^[:punct:]\\s])",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(\\d+\\.\\d+\\.\\d+)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(\\d+\\.\\d+\\.\\d+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "([^/]+/[^/]+/issue/\\d+)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "([^/]+/[^/]+/issue/\\d+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(\\d{4}-\\d{2}-\\d{2}\\s\\d+:\\d{2}:\\d{2})",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(\\d{4}-\\d{2}-\\d{2}\\s\\d+:\\d{2}:\\d{2})",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "([-+]?\\d+N?)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "([-+]?\\d+N?)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "([-+]?\\d+/\\d+)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "([-+]?\\d+/\\d+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(\\[([^\\]]+)\\]:([ ]+)(\\S+))", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(\\[([^\\]]+)\\]:([ ]+)(\\S+))", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(require [\\'\\\"].*mysqltuner\\.pl[\\'\\\"];?)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(require [\\'\\\"].*mysqltuner\\.pl[\\'\\\"];?)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(?P<placeholder>:\\w+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(?P<placeholder>:\\w+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(Exon .+\\s+)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(Exon .+\\s+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(Exon .+\\s+Supporting .+)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(Exon .+\\s+Supporting .+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(\\[[^\\]]+\\])", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(\\[[^\\]]+\\])", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(height=\\d{3,4})", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(height=\\d{3,4})", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(theme-id=\\d{1,7})", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(theme-id=\\d{1,7})", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(<hr\\s*?/?>)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(<hr\\s*?/?>)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(<!\\-\\-.*?\\-\\->)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(<!\\-\\-.*?\\-\\->)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(use Test::More;.*?\\n)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(use Test::More;.*?\\n)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(<head[^>]*>)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(<head[^>]*>)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(<figure[^>]*>)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(<figure[^>]*>)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(<pre[^>]*>.+?</pre>)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(<pre[^>]*>.+?</pre>)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(\\%main::mycalc\\s*=\\s*\\()", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(\\%main::mycalc\\s*=\\s*\\()", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(\\%main::myvar\\s*=\\s*\\()", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(\\%main::myvar\\s*=\\s*\\()", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(\\%main::mystat\\s*=\\s*\\()", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(\\%main::mystat\\s*=\\s*\\()", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(Apple\\s?TV)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(Apple\\s?TV)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "([\\w\\.-]+)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "([\\w\\.-]+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(?<snippet>\\d+)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(?<snippet>\\d+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(?<name>[\\w+\\-.@]+)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(?<name>[\\w+\\-.@]+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "([^\\n]{72,})", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "([^\\n]{72,})", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 541usize,
        id: "1d1a1550f2dc8666",
        pattern: "((<a[^<]+>)([^<\\a>]*?)</a>)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/services/inline_uploads.rb",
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
        index: 2380usize,
        id: "0a7555ba7181761a",
        pattern: "([Bb]ugs?\\s*\\#?\\s*(\\d+))",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/importxml.pl",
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
        index: 2577usize,
        id: "440e7a7ff708e6fd",
        pattern: "([°'\"]+[NESW])",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/GpsPoint.php",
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
        index: 728usize,
        id: "8c27166da446421b",
        pattern: "(.+[0-9]{2}:[0-9]{2}:[0-9]{2}\\s[0-9]{4}\\s.[0-9]{4}:)",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Reports/Hgblame.php",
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
        index: 2448usize,
        id: "b8041db3b9cd746f",
        pattern: "([\\w\\.\\-\\+]+@[a-z0-9\\-]+\\.[a-z0-9\\-\\.]+[^[:punct:]\\s])",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/helpers/url_helper.php",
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
        index: 2764usize,
        id: "a941c81ee3c0bdad",
        pattern: "(\\d+\\.\\d+\\.\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/Schema/MariaDbSchemaState.php",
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
        index: 2486usize,
        id: "ab4c972265750e93",
        pattern: "([^/]+/[^/]+/issue/\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/extensions/MoreBugUrl/lib/BitBucket.pm",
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
        index: 2792usize,
        id: "9d2ed0048b3d8a56",
        pattern: "(\\d{4}-\\d{2}-\\d{2}\\s\\d+:\\d{2}:\\d{2})",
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
        index: 2307usize,
        id: "1efaf65128173215",
        pattern: "([-+]?\\d+N?)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/BetterThanTomorrow/calva/blob/4c99d3ef0415ed87eba8c657d9da1db153a461f8/clojure.tmLanguage.json",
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
        index: 2306usize,
        id: "da236c47ae77e89e",
        pattern: "([-+]?\\d+/\\d+)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/BetterThanTomorrow/calva/blob/4c99d3ef0415ed87eba8c657d9da1db153a461f8/clojure.tmLanguage.json",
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
        index: 2679usize,
        id: "f2445aa82e41dd0c",
        pattern: "(\\[([^\\]]+)\\]:([ ]+)(\\S+))",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/services/inline_uploads.rb",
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
        index: 3178usize,
        id: "1ce4824880ac9a93",
        pattern: "(require [\\'\\\"].*mysqltuner\\.pl[\\'\\\"];?)",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/refactor_mocks.pl",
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
        index: 1412usize,
        id: "5bbbd280f0713f04",
        pattern: "(?P<placeholder>:\\w+)",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/sqlite/Command.php",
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
        index: 1933usize,
        id: "539546407215a8b3",
        pattern: "(Exon .+\\s+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Genewise.pm",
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
        index: 1934usize,
        id: "7161fd9437f2050f",
        pattern: "(Exon .+\\s+Supporting .+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Genewise.pm",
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
        index: 2684usize,
        id: "c0ce7f55fcc8f512",
        pattern: "(\\[[^\\]]+\\])",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Config/Schema/Mapping.php",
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
        index: 3069usize,
        id: "3aa3707b41a4d6cb",
        pattern: "(height=\\d{3,4})",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/codepen_tag.rb",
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
        index: 3218usize,
        id: "83363ba4822dc2ba",
        pattern: "(theme-id=\\d{1,7})",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/codepen_tag.rb",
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
        index: 801usize,
        id: "4a74a5144e5c41aa",
        pattern: "(<hr\\s*?/?>)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 766usize,
        id: "16423787ee6d5118",
        pattern: "(<!\\-\\-.*?\\-\\->)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Typography.php",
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
        index: 3229usize,
        id: "9f52c567f67204b6",
        pattern: "(use Test::More;.*?\\n)",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/refactor_mocks.pl",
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
        index: 799usize,
        id: "08134a356d6b4b9e",
        pattern: "(<head[^>]*>)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/index.php",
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
        index: 796usize,
        id: "454dff562a179dbc",
        pattern: "(<figure[^>]*>)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/blocks/playlist.php",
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
        index: 810usize,
        id: "84412de446666905",
        pattern: "(<pre[^>]*>.+?</pre>)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-oembed.php",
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
        index: 2587usize,
        id: "79caf70f0ebd7d16",
        pattern: "(\\%main::mycalc\\s*=\\s*\\()",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/refactor_mocks.pl",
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
        index: 2589usize,
        id: "7efe54327a937cbc",
        pattern: "(\\%main::myvar\\s*=\\s*\\()",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/refactor_mocks.pl",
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
        index: 2588usize,
        id: "dace40767d72f73d",
        pattern: "(\\%main::mystat\\s*=\\s*\\()",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/refactor_mocks.pl",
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
        index: 1833usize,
        id: "f44641964d14db8a",
        pattern: "(Apple\\s?TV)",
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
        index: 2446usize,
        id: "12ca1beab3e7283d",
        pattern: "([\\w\\.-]+)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/domain.yar",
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
        index: 1363usize,
        id: "4b0e15b5544d7879",
        pattern: "(?<snippet>\\d+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/app/models/personal_snippet.rb",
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
        index: 1349usize,
        id: "776a7bca0018a17a",
        pattern: "(?<name>[\\w+\\-.@]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/tap_constants.rb",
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
        index: 2520usize,
        id: "7fb70b8238a1998d",
        pattern: "([^\\n]{72,})",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_vcard.php",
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
    fn setup_rust_1d1a1550f2dc8666(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1D1A1550F2DC8666, GROUP_NAME, "count_rust_a_a_a_1d1a1550f2dc8666")]
    #[bench::empty(args = (0usize), setup = setup_rust_1d1a1550f2dc8666)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d1a1550f2dc8666)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d1a1550f2dc8666)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d1a1550f2dc8666)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d1a1550f2dc8666)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d1a1550f2dc8666)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d1a1550f2dc8666)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d1a1550f2dc8666)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d1a1550f2dc8666)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d1a1550f2dc8666)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d1a1550f2dc8666)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d1a1550f2dc8666)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d1a1550f2dc8666)]
    fn rust_1d1a1550f2dc8666(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d1a1550f2dc8666"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d1a1550f2dc8666(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D1A1550F2DC8666,
        GROUP_NAME,
        "count_rust_a_a_a_1d1a1550f2dc8666"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d1a1550f2dc8666)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d1a1550f2dc8666)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d1a1550f2dc8666)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d1a1550f2dc8666)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d1a1550f2dc8666)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d1a1550f2dc8666)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d1a1550f2dc8666)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d1a1550f2dc8666)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d1a1550f2dc8666)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d1a1550f2dc8666)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d1a1550f2dc8666)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d1a1550f2dc8666)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d1a1550f2dc8666)]
    fn reference_1d1a1550f2dc8666(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d1a1550f2dc8666"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a7555ba7181761a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A7555BA7181761A,
        GROUP_NAME,
        "count_pcre_bb_ugs_s_s_0a7555ba7181761a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a7555ba7181761a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a7555ba7181761a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a7555ba7181761a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a7555ba7181761a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a7555ba7181761a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a7555ba7181761a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a7555ba7181761a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a7555ba7181761a)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a7555ba7181761a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a7555ba7181761a)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a7555ba7181761a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a7555ba7181761a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a7555ba7181761a)]
    fn native_0a7555ba7181761a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a7555ba7181761a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a7555ba7181761a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A7555BA7181761A,
        GROUP_NAME,
        "count_rust_bb_ugs_s_s_0a7555ba7181761a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a7555ba7181761a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a7555ba7181761a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a7555ba7181761a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a7555ba7181761a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a7555ba7181761a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a7555ba7181761a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a7555ba7181761a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a7555ba7181761a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a7555ba7181761a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a7555ba7181761a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a7555ba7181761a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a7555ba7181761a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a7555ba7181761a)]
    fn rust_0a7555ba7181761a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a7555ba7181761a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a7555ba7181761a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A7555BA7181761A,
        GROUP_NAME,
        "count_rust_bb_ugs_s_s_0a7555ba7181761a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a7555ba7181761a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a7555ba7181761a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a7555ba7181761a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a7555ba7181761a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a7555ba7181761a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a7555ba7181761a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a7555ba7181761a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a7555ba7181761a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a7555ba7181761a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a7555ba7181761a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a7555ba7181761a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a7555ba7181761a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a7555ba7181761a)]
    fn reference_0a7555ba7181761a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a7555ba7181761a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_440e7a7ff708e6fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_440E7A7FF708E6FD,
        GROUP_NAME,
        "count_pcre_nesw_440e7a7ff708e6fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_440e7a7ff708e6fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_440e7a7ff708e6fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_440e7a7ff708e6fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_440e7a7ff708e6fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_440e7a7ff708e6fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_440e7a7ff708e6fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_440e7a7ff708e6fd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_440e7a7ff708e6fd)]
    #[bench::space_run(args = (8usize), setup = setup_native_440e7a7ff708e6fd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_440e7a7ff708e6fd)]
    #[bench::alternating(args = (10usize), setup = setup_native_440e7a7ff708e6fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_440e7a7ff708e6fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_440e7a7ff708e6fd)]
    fn native_440e7a7ff708e6fd(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_440e7a7ff708e6fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_440e7a7ff708e6fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_440E7A7FF708E6FD, GROUP_NAME, "count_rust_nesw_440e7a7ff708e6fd")]
    #[bench::empty(args = (0usize), setup = setup_rust_440e7a7ff708e6fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_440e7a7ff708e6fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_440e7a7ff708e6fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_440e7a7ff708e6fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_440e7a7ff708e6fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_440e7a7ff708e6fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_440e7a7ff708e6fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_440e7a7ff708e6fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_440e7a7ff708e6fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_440e7a7ff708e6fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_440e7a7ff708e6fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_440e7a7ff708e6fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_440e7a7ff708e6fd)]
    fn rust_440e7a7ff708e6fd(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_440e7a7ff708e6fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_440e7a7ff708e6fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_440E7A7FF708E6FD,
        GROUP_NAME,
        "count_rust_nesw_440e7a7ff708e6fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_440e7a7ff708e6fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_440e7a7ff708e6fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_440e7a7ff708e6fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_440e7a7ff708e6fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_440e7a7ff708e6fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_440e7a7ff708e6fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_440e7a7ff708e6fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_440e7a7ff708e6fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_440e7a7ff708e6fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_440e7a7ff708e6fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_440e7a7ff708e6fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_440e7a7ff708e6fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_440e7a7ff708e6fd)]
    fn reference_440e7a7ff708e6fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_440e7a7ff708e6fd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c27166da446421b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C27166DA446421B,
        GROUP_NAME,
        "count_pcre_0_9_2_0_8c27166da446421b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c27166da446421b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c27166da446421b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c27166da446421b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c27166da446421b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c27166da446421b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c27166da446421b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c27166da446421b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c27166da446421b)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c27166da446421b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c27166da446421b)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c27166da446421b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c27166da446421b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c27166da446421b)]
    fn native_8c27166da446421b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c27166da446421b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c27166da446421b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C27166DA446421B,
        GROUP_NAME,
        "count_rust_0_9_2_0_8c27166da446421b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c27166da446421b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c27166da446421b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c27166da446421b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c27166da446421b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c27166da446421b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c27166da446421b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c27166da446421b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c27166da446421b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c27166da446421b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c27166da446421b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c27166da446421b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c27166da446421b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c27166da446421b)]
    fn rust_8c27166da446421b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c27166da446421b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c27166da446421b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C27166DA446421B,
        GROUP_NAME,
        "count_rust_0_9_2_0_8c27166da446421b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c27166da446421b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c27166da446421b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c27166da446421b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c27166da446421b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c27166da446421b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c27166da446421b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c27166da446421b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c27166da446421b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c27166da446421b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c27166da446421b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c27166da446421b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c27166da446421b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c27166da446421b)]
    fn reference_8c27166da446421b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c27166da446421b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8041db3b9cd746f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8041DB3B9CD746F,
        GROUP_NAME,
        "count_pcre_w_a_z0_9_b8041db3b9cd746f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8041db3b9cd746f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8041db3b9cd746f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8041db3b9cd746f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8041db3b9cd746f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8041db3b9cd746f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8041db3b9cd746f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8041db3b9cd746f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8041db3b9cd746f)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8041db3b9cd746f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8041db3b9cd746f)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8041db3b9cd746f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8041db3b9cd746f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8041db3b9cd746f)]
    fn native_b8041db3b9cd746f(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8041db3b9cd746f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8041db3b9cd746f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8041DB3B9CD746F,
        GROUP_NAME,
        "count_rust_w_a_z0_9_b8041db3b9cd746f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8041db3b9cd746f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8041db3b9cd746f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8041db3b9cd746f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8041db3b9cd746f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8041db3b9cd746f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8041db3b9cd746f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8041db3b9cd746f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8041db3b9cd746f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8041db3b9cd746f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8041db3b9cd746f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8041db3b9cd746f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8041db3b9cd746f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8041db3b9cd746f)]
    fn rust_b8041db3b9cd746f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8041db3b9cd746f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8041db3b9cd746f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8041DB3B9CD746F,
        GROUP_NAME,
        "count_rust_w_a_z0_9_b8041db3b9cd746f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8041db3b9cd746f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8041db3b9cd746f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8041db3b9cd746f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8041db3b9cd746f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8041db3b9cd746f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8041db3b9cd746f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8041db3b9cd746f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8041db3b9cd746f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8041db3b9cd746f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8041db3b9cd746f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8041db3b9cd746f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8041db3b9cd746f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8041db3b9cd746f)]
    fn reference_b8041db3b9cd746f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8041db3b9cd746f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a941c81ee3c0bdad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A941C81EE3C0BDAD,
        GROUP_NAME,
        "count_pcre_d_d_d_a941c81ee3c0bdad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a941c81ee3c0bdad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a941c81ee3c0bdad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a941c81ee3c0bdad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a941c81ee3c0bdad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a941c81ee3c0bdad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a941c81ee3c0bdad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a941c81ee3c0bdad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a941c81ee3c0bdad)]
    #[bench::space_run(args = (8usize), setup = setup_native_a941c81ee3c0bdad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a941c81ee3c0bdad)]
    #[bench::alternating(args = (10usize), setup = setup_native_a941c81ee3c0bdad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a941c81ee3c0bdad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a941c81ee3c0bdad)]
    fn native_a941c81ee3c0bdad(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a941c81ee3c0bdad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a941c81ee3c0bdad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A941C81EE3C0BDAD, GROUP_NAME, "count_rust_d_d_d_a941c81ee3c0bdad")]
    #[bench::empty(args = (0usize), setup = setup_rust_a941c81ee3c0bdad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a941c81ee3c0bdad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a941c81ee3c0bdad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a941c81ee3c0bdad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a941c81ee3c0bdad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a941c81ee3c0bdad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a941c81ee3c0bdad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a941c81ee3c0bdad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a941c81ee3c0bdad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a941c81ee3c0bdad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a941c81ee3c0bdad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a941c81ee3c0bdad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a941c81ee3c0bdad)]
    fn rust_a941c81ee3c0bdad(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a941c81ee3c0bdad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a941c81ee3c0bdad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A941C81EE3C0BDAD,
        GROUP_NAME,
        "count_rust_d_d_d_a941c81ee3c0bdad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a941c81ee3c0bdad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a941c81ee3c0bdad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a941c81ee3c0bdad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a941c81ee3c0bdad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a941c81ee3c0bdad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a941c81ee3c0bdad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a941c81ee3c0bdad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a941c81ee3c0bdad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a941c81ee3c0bdad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a941c81ee3c0bdad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a941c81ee3c0bdad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a941c81ee3c0bdad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a941c81ee3c0bdad)]
    fn reference_a941c81ee3c0bdad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a941c81ee3c0bdad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ab4c972265750e93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AB4C972265750E93,
        GROUP_NAME,
        "count_pcre_issue_d_ab4c972265750e93"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ab4c972265750e93)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ab4c972265750e93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ab4c972265750e93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ab4c972265750e93)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ab4c972265750e93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ab4c972265750e93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ab4c972265750e93)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ab4c972265750e93)]
    #[bench::space_run(args = (8usize), setup = setup_native_ab4c972265750e93)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ab4c972265750e93)]
    #[bench::alternating(args = (10usize), setup = setup_native_ab4c972265750e93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ab4c972265750e93)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ab4c972265750e93)]
    fn native_ab4c972265750e93(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ab4c972265750e93"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab4c972265750e93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB4C972265750E93,
        GROUP_NAME,
        "count_rust_issue_d_ab4c972265750e93"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab4c972265750e93)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab4c972265750e93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab4c972265750e93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab4c972265750e93)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab4c972265750e93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab4c972265750e93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab4c972265750e93)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab4c972265750e93)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab4c972265750e93)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab4c972265750e93)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab4c972265750e93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab4c972265750e93)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab4c972265750e93)]
    fn rust_ab4c972265750e93(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab4c972265750e93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab4c972265750e93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB4C972265750E93,
        GROUP_NAME,
        "count_rust_issue_d_ab4c972265750e93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab4c972265750e93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab4c972265750e93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab4c972265750e93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab4c972265750e93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab4c972265750e93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab4c972265750e93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab4c972265750e93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab4c972265750e93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab4c972265750e93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab4c972265750e93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab4c972265750e93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab4c972265750e93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab4c972265750e93)]
    fn reference_ab4c972265750e93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab4c972265750e93"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d2ed0048b3d8a56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D2ED0048B3D8A56,
        GROUP_NAME,
        "count_pcre_d_4_d_2_9d2ed0048b3d8a56"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d2ed0048b3d8a56)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d2ed0048b3d8a56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d2ed0048b3d8a56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d2ed0048b3d8a56)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d2ed0048b3d8a56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d2ed0048b3d8a56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d2ed0048b3d8a56)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d2ed0048b3d8a56)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d2ed0048b3d8a56)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d2ed0048b3d8a56)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d2ed0048b3d8a56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d2ed0048b3d8a56)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d2ed0048b3d8a56)]
    fn native_9d2ed0048b3d8a56(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d2ed0048b3d8a56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d2ed0048b3d8a56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D2ED0048B3D8A56,
        GROUP_NAME,
        "count_rust_d_4_d_2_9d2ed0048b3d8a56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d2ed0048b3d8a56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d2ed0048b3d8a56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d2ed0048b3d8a56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d2ed0048b3d8a56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d2ed0048b3d8a56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d2ed0048b3d8a56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d2ed0048b3d8a56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d2ed0048b3d8a56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d2ed0048b3d8a56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d2ed0048b3d8a56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d2ed0048b3d8a56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d2ed0048b3d8a56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d2ed0048b3d8a56)]
    fn rust_9d2ed0048b3d8a56(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d2ed0048b3d8a56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d2ed0048b3d8a56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D2ED0048B3D8A56,
        GROUP_NAME,
        "count_rust_d_4_d_2_9d2ed0048b3d8a56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d2ed0048b3d8a56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d2ed0048b3d8a56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d2ed0048b3d8a56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d2ed0048b3d8a56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d2ed0048b3d8a56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d2ed0048b3d8a56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d2ed0048b3d8a56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d2ed0048b3d8a56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d2ed0048b3d8a56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d2ed0048b3d8a56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d2ed0048b3d8a56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d2ed0048b3d8a56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d2ed0048b3d8a56)]
    fn reference_9d2ed0048b3d8a56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d2ed0048b3d8a56"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1efaf65128173215(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1EFAF65128173215, GROUP_NAME, "count_pcre_d_n_1efaf65128173215")]
    #[bench::empty(args = (0usize), setup = setup_native_1efaf65128173215)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1efaf65128173215)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1efaf65128173215)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1efaf65128173215)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1efaf65128173215)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1efaf65128173215)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1efaf65128173215)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1efaf65128173215)]
    #[bench::space_run(args = (8usize), setup = setup_native_1efaf65128173215)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1efaf65128173215)]
    #[bench::alternating(args = (10usize), setup = setup_native_1efaf65128173215)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1efaf65128173215)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1efaf65128173215)]
    fn native_1efaf65128173215(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1efaf65128173215"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1efaf65128173215(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1EFAF65128173215, GROUP_NAME, "count_rust_d_n_1efaf65128173215")]
    #[bench::empty(args = (0usize), setup = setup_rust_1efaf65128173215)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1efaf65128173215)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1efaf65128173215)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1efaf65128173215)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1efaf65128173215)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1efaf65128173215)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1efaf65128173215)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1efaf65128173215)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1efaf65128173215)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1efaf65128173215)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1efaf65128173215)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1efaf65128173215)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1efaf65128173215)]
    fn rust_1efaf65128173215(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1efaf65128173215"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1efaf65128173215(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EFAF65128173215,
        GROUP_NAME,
        "count_rust_d_n_1efaf65128173215"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1efaf65128173215)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1efaf65128173215)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1efaf65128173215)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1efaf65128173215)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1efaf65128173215)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1efaf65128173215)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1efaf65128173215)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1efaf65128173215)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1efaf65128173215)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1efaf65128173215)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1efaf65128173215)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1efaf65128173215)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1efaf65128173215)]
    fn reference_1efaf65128173215(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1efaf65128173215"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da236c47ae77e89e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_DA236C47AE77E89E, GROUP_NAME, "count_pcre_d_d_da236c47ae77e89e")]
    #[bench::empty(args = (0usize), setup = setup_native_da236c47ae77e89e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da236c47ae77e89e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da236c47ae77e89e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da236c47ae77e89e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da236c47ae77e89e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da236c47ae77e89e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da236c47ae77e89e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da236c47ae77e89e)]
    #[bench::space_run(args = (8usize), setup = setup_native_da236c47ae77e89e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da236c47ae77e89e)]
    #[bench::alternating(args = (10usize), setup = setup_native_da236c47ae77e89e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da236c47ae77e89e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da236c47ae77e89e)]
    fn native_da236c47ae77e89e(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da236c47ae77e89e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da236c47ae77e89e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DA236C47AE77E89E, GROUP_NAME, "count_rust_d_d_da236c47ae77e89e")]
    #[bench::empty(args = (0usize), setup = setup_rust_da236c47ae77e89e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da236c47ae77e89e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da236c47ae77e89e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da236c47ae77e89e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da236c47ae77e89e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da236c47ae77e89e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da236c47ae77e89e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da236c47ae77e89e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da236c47ae77e89e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da236c47ae77e89e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da236c47ae77e89e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da236c47ae77e89e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da236c47ae77e89e)]
    fn rust_da236c47ae77e89e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da236c47ae77e89e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da236c47ae77e89e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA236C47AE77E89E,
        GROUP_NAME,
        "count_rust_d_d_da236c47ae77e89e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da236c47ae77e89e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da236c47ae77e89e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da236c47ae77e89e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da236c47ae77e89e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da236c47ae77e89e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da236c47ae77e89e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da236c47ae77e89e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da236c47ae77e89e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da236c47ae77e89e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da236c47ae77e89e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da236c47ae77e89e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da236c47ae77e89e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da236c47ae77e89e)]
    fn reference_da236c47ae77e89e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da236c47ae77e89e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f2445aa82e41dd0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F2445AA82E41DD0C, GROUP_NAME, "count_pcre_s_f2445aa82e41dd0c")]
    #[bench::empty(args = (0usize), setup = setup_native_f2445aa82e41dd0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f2445aa82e41dd0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f2445aa82e41dd0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f2445aa82e41dd0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f2445aa82e41dd0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f2445aa82e41dd0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f2445aa82e41dd0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f2445aa82e41dd0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f2445aa82e41dd0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f2445aa82e41dd0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f2445aa82e41dd0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f2445aa82e41dd0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f2445aa82e41dd0c)]
    fn native_f2445aa82e41dd0c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f2445aa82e41dd0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2445aa82e41dd0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F2445AA82E41DD0C, GROUP_NAME, "count_rust_s_f2445aa82e41dd0c")]
    #[bench::empty(args = (0usize), setup = setup_rust_f2445aa82e41dd0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2445aa82e41dd0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2445aa82e41dd0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2445aa82e41dd0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2445aa82e41dd0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2445aa82e41dd0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2445aa82e41dd0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2445aa82e41dd0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2445aa82e41dd0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2445aa82e41dd0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2445aa82e41dd0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2445aa82e41dd0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2445aa82e41dd0c)]
    fn rust_f2445aa82e41dd0c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2445aa82e41dd0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2445aa82e41dd0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2445AA82E41DD0C,
        GROUP_NAME,
        "count_rust_s_f2445aa82e41dd0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2445aa82e41dd0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2445aa82e41dd0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2445aa82e41dd0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2445aa82e41dd0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2445aa82e41dd0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2445aa82e41dd0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2445aa82e41dd0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2445aa82e41dd0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2445aa82e41dd0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2445aa82e41dd0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2445aa82e41dd0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2445aa82e41dd0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2445aa82e41dd0c)]
    fn reference_f2445aa82e41dd0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2445aa82e41dd0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ce4824880ac9a93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CE4824880AC9A93,
        GROUP_NAME,
        "count_rust_require_mysqltuner_pl_1ce4824880ac9a93"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ce4824880ac9a93)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ce4824880ac9a93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ce4824880ac9a93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ce4824880ac9a93)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ce4824880ac9a93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ce4824880ac9a93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ce4824880ac9a93)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ce4824880ac9a93)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ce4824880ac9a93)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ce4824880ac9a93)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ce4824880ac9a93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ce4824880ac9a93)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ce4824880ac9a93)]
    fn rust_1ce4824880ac9a93(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ce4824880ac9a93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ce4824880ac9a93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CE4824880AC9A93,
        GROUP_NAME,
        "count_rust_require_mysqltuner_pl_1ce4824880ac9a93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ce4824880ac9a93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ce4824880ac9a93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ce4824880ac9a93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ce4824880ac9a93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ce4824880ac9a93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ce4824880ac9a93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ce4824880ac9a93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ce4824880ac9a93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ce4824880ac9a93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ce4824880ac9a93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ce4824880ac9a93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ce4824880ac9a93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ce4824880ac9a93)]
    fn reference_1ce4824880ac9a93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ce4824880ac9a93"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5bbbd280f0713f04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5BBBD280F0713F04,
        GROUP_NAME,
        "count_pcre_p_placeholder_w_5bbbd280f0713f04"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5bbbd280f0713f04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5bbbd280f0713f04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5bbbd280f0713f04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5bbbd280f0713f04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5bbbd280f0713f04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5bbbd280f0713f04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5bbbd280f0713f04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5bbbd280f0713f04)]
    #[bench::space_run(args = (8usize), setup = setup_native_5bbbd280f0713f04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5bbbd280f0713f04)]
    #[bench::alternating(args = (10usize), setup = setup_native_5bbbd280f0713f04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5bbbd280f0713f04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5bbbd280f0713f04)]
    fn native_5bbbd280f0713f04(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5bbbd280f0713f04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5bbbd280f0713f04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BBBD280F0713F04,
        GROUP_NAME,
        "count_rust_p_placeholder_w_5bbbd280f0713f04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5bbbd280f0713f04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bbbd280f0713f04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bbbd280f0713f04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bbbd280f0713f04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bbbd280f0713f04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bbbd280f0713f04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bbbd280f0713f04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bbbd280f0713f04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bbbd280f0713f04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bbbd280f0713f04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bbbd280f0713f04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bbbd280f0713f04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bbbd280f0713f04)]
    fn rust_5bbbd280f0713f04(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bbbd280f0713f04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bbbd280f0713f04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BBBD280F0713F04,
        GROUP_NAME,
        "count_rust_p_placeholder_w_5bbbd280f0713f04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bbbd280f0713f04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bbbd280f0713f04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bbbd280f0713f04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bbbd280f0713f04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bbbd280f0713f04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bbbd280f0713f04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bbbd280f0713f04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bbbd280f0713f04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bbbd280f0713f04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bbbd280f0713f04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bbbd280f0713f04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bbbd280f0713f04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bbbd280f0713f04)]
    fn reference_5bbbd280f0713f04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bbbd280f0713f04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_539546407215a8b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_539546407215A8B3,
        GROUP_NAME,
        "count_rust_exon_s_539546407215a8b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_539546407215a8b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_539546407215a8b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_539546407215a8b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_539546407215a8b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_539546407215a8b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_539546407215a8b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_539546407215a8b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_539546407215a8b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_539546407215a8b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_539546407215a8b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_539546407215a8b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_539546407215a8b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_539546407215a8b3)]
    fn rust_539546407215a8b3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_539546407215a8b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_539546407215a8b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_539546407215A8B3,
        GROUP_NAME,
        "count_rust_exon_s_539546407215a8b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_539546407215a8b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_539546407215a8b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_539546407215a8b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_539546407215a8b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_539546407215a8b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_539546407215a8b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_539546407215a8b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_539546407215a8b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_539546407215a8b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_539546407215a8b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_539546407215a8b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_539546407215a8b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_539546407215a8b3)]
    fn reference_539546407215a8b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_539546407215a8b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7161fd9437f2050f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7161FD9437F2050F,
        GROUP_NAME,
        "count_rust_exon_s_supporting_7161fd9437f2050f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7161fd9437f2050f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7161fd9437f2050f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7161fd9437f2050f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7161fd9437f2050f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7161fd9437f2050f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7161fd9437f2050f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7161fd9437f2050f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7161fd9437f2050f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7161fd9437f2050f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7161fd9437f2050f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7161fd9437f2050f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7161fd9437f2050f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7161fd9437f2050f)]
    fn rust_7161fd9437f2050f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7161fd9437f2050f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7161fd9437f2050f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7161FD9437F2050F,
        GROUP_NAME,
        "count_rust_exon_s_supporting_7161fd9437f2050f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7161fd9437f2050f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7161fd9437f2050f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7161fd9437f2050f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7161fd9437f2050f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7161fd9437f2050f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7161fd9437f2050f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7161fd9437f2050f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7161fd9437f2050f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7161fd9437f2050f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7161fd9437f2050f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7161fd9437f2050f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7161fd9437f2050f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7161fd9437f2050f)]
    fn reference_7161fd9437f2050f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7161fd9437f2050f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c0ce7f55fcc8f512(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C0CE7F55FCC8F512,
        GROUP_NAME,
        "count_pcre_pattern_c0ce7f55fcc8f512"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c0ce7f55fcc8f512)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c0ce7f55fcc8f512)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c0ce7f55fcc8f512)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c0ce7f55fcc8f512)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c0ce7f55fcc8f512)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c0ce7f55fcc8f512)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c0ce7f55fcc8f512)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c0ce7f55fcc8f512)]
    #[bench::space_run(args = (8usize), setup = setup_native_c0ce7f55fcc8f512)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c0ce7f55fcc8f512)]
    #[bench::alternating(args = (10usize), setup = setup_native_c0ce7f55fcc8f512)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c0ce7f55fcc8f512)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c0ce7f55fcc8f512)]
    fn native_c0ce7f55fcc8f512(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c0ce7f55fcc8f512"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0ce7f55fcc8f512(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0CE7F55FCC8F512,
        GROUP_NAME,
        "count_rust_pattern_c0ce7f55fcc8f512"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0ce7f55fcc8f512)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0ce7f55fcc8f512)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0ce7f55fcc8f512)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0ce7f55fcc8f512)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0ce7f55fcc8f512)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0ce7f55fcc8f512)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0ce7f55fcc8f512)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0ce7f55fcc8f512)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0ce7f55fcc8f512)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0ce7f55fcc8f512)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0ce7f55fcc8f512)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0ce7f55fcc8f512)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0ce7f55fcc8f512)]
    fn rust_c0ce7f55fcc8f512(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0ce7f55fcc8f512"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0ce7f55fcc8f512(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0CE7F55FCC8F512,
        GROUP_NAME,
        "count_rust_pattern_c0ce7f55fcc8f512"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0ce7f55fcc8f512)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0ce7f55fcc8f512)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0ce7f55fcc8f512)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0ce7f55fcc8f512)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0ce7f55fcc8f512)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0ce7f55fcc8f512)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0ce7f55fcc8f512)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0ce7f55fcc8f512)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0ce7f55fcc8f512)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0ce7f55fcc8f512)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0ce7f55fcc8f512)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0ce7f55fcc8f512)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0ce7f55fcc8f512)]
    fn reference_c0ce7f55fcc8f512(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0ce7f55fcc8f512"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3aa3707b41a4d6cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3AA3707B41A4D6CB,
        GROUP_NAME,
        "count_pcre_height_d_3_4_3aa3707b41a4d6cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3aa3707b41a4d6cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3aa3707b41a4d6cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3aa3707b41a4d6cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3aa3707b41a4d6cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3aa3707b41a4d6cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3aa3707b41a4d6cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3aa3707b41a4d6cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3aa3707b41a4d6cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_3aa3707b41a4d6cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3aa3707b41a4d6cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_3aa3707b41a4d6cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3aa3707b41a4d6cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3aa3707b41a4d6cb)]
    fn native_3aa3707b41a4d6cb(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3aa3707b41a4d6cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3aa3707b41a4d6cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3AA3707B41A4D6CB,
        GROUP_NAME,
        "count_rust_height_d_3_4_3aa3707b41a4d6cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3aa3707b41a4d6cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3aa3707b41a4d6cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3aa3707b41a4d6cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3aa3707b41a4d6cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3aa3707b41a4d6cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3aa3707b41a4d6cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3aa3707b41a4d6cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3aa3707b41a4d6cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3aa3707b41a4d6cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3aa3707b41a4d6cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3aa3707b41a4d6cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3aa3707b41a4d6cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3aa3707b41a4d6cb)]
    fn rust_3aa3707b41a4d6cb(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3aa3707b41a4d6cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3aa3707b41a4d6cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AA3707B41A4D6CB,
        GROUP_NAME,
        "count_rust_height_d_3_4_3aa3707b41a4d6cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3aa3707b41a4d6cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3aa3707b41a4d6cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3aa3707b41a4d6cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3aa3707b41a4d6cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3aa3707b41a4d6cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3aa3707b41a4d6cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3aa3707b41a4d6cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3aa3707b41a4d6cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3aa3707b41a4d6cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3aa3707b41a4d6cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3aa3707b41a4d6cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3aa3707b41a4d6cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3aa3707b41a4d6cb)]
    fn reference_3aa3707b41a4d6cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3aa3707b41a4d6cb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_83363ba4822dc2ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_83363BA4822DC2BA,
        GROUP_NAME,
        "count_pcre_theme_id_d_1_83363ba4822dc2ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_83363ba4822dc2ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_83363ba4822dc2ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_83363ba4822dc2ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_83363ba4822dc2ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_83363ba4822dc2ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_83363ba4822dc2ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_83363ba4822dc2ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_83363ba4822dc2ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_83363ba4822dc2ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_83363ba4822dc2ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_83363ba4822dc2ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_83363ba4822dc2ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_83363ba4822dc2ba)]
    fn native_83363ba4822dc2ba(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_83363ba4822dc2ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83363ba4822dc2ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_83363BA4822DC2BA,
        GROUP_NAME,
        "count_rust_theme_id_d_1_83363ba4822dc2ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_83363ba4822dc2ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83363ba4822dc2ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83363ba4822dc2ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83363ba4822dc2ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83363ba4822dc2ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83363ba4822dc2ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83363ba4822dc2ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83363ba4822dc2ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83363ba4822dc2ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83363ba4822dc2ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83363ba4822dc2ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83363ba4822dc2ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83363ba4822dc2ba)]
    fn rust_83363ba4822dc2ba(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83363ba4822dc2ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83363ba4822dc2ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83363BA4822DC2BA,
        GROUP_NAME,
        "count_rust_theme_id_d_1_83363ba4822dc2ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83363ba4822dc2ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83363ba4822dc2ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83363ba4822dc2ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83363ba4822dc2ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83363ba4822dc2ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83363ba4822dc2ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83363ba4822dc2ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83363ba4822dc2ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83363ba4822dc2ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83363ba4822dc2ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83363ba4822dc2ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83363ba4822dc2ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83363ba4822dc2ba)]
    fn reference_83363ba4822dc2ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83363ba4822dc2ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a74a5144e5c41aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4A74A5144E5C41AA, GROUP_NAME, "count_rust_hr_s_4a74a5144e5c41aa")]
    #[bench::empty(args = (0usize), setup = setup_rust_4a74a5144e5c41aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a74a5144e5c41aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a74a5144e5c41aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a74a5144e5c41aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a74a5144e5c41aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a74a5144e5c41aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a74a5144e5c41aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a74a5144e5c41aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a74a5144e5c41aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a74a5144e5c41aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a74a5144e5c41aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a74a5144e5c41aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a74a5144e5c41aa)]
    fn rust_4a74a5144e5c41aa(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a74a5144e5c41aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a74a5144e5c41aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A74A5144E5C41AA,
        GROUP_NAME,
        "count_rust_hr_s_4a74a5144e5c41aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a74a5144e5c41aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a74a5144e5c41aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a74a5144e5c41aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a74a5144e5c41aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a74a5144e5c41aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a74a5144e5c41aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a74a5144e5c41aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a74a5144e5c41aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a74a5144e5c41aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a74a5144e5c41aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a74a5144e5c41aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a74a5144e5c41aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a74a5144e5c41aa)]
    fn reference_4a74a5144e5c41aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a74a5144e5c41aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16423787ee6d5118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16423787EE6D5118,
        GROUP_NAME,
        "count_rust_pattern_16423787ee6d5118"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16423787ee6d5118)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16423787ee6d5118)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16423787ee6d5118)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16423787ee6d5118)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16423787ee6d5118)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16423787ee6d5118)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16423787ee6d5118)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16423787ee6d5118)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16423787ee6d5118)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16423787ee6d5118)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16423787ee6d5118)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16423787ee6d5118)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16423787ee6d5118)]
    fn rust_16423787ee6d5118(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16423787ee6d5118"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16423787ee6d5118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16423787EE6D5118,
        GROUP_NAME,
        "count_rust_pattern_16423787ee6d5118"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16423787ee6d5118)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16423787ee6d5118)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16423787ee6d5118)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16423787ee6d5118)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16423787ee6d5118)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16423787ee6d5118)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16423787ee6d5118)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16423787ee6d5118)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16423787ee6d5118)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16423787ee6d5118)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16423787ee6d5118)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16423787ee6d5118)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16423787ee6d5118)]
    fn reference_16423787ee6d5118(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16423787ee6d5118"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f52c567f67204b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F52C567F67204B6,
        GROUP_NAME,
        "count_rust_use_test_more_n_9f52c567f67204b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f52c567f67204b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f52c567f67204b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f52c567f67204b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f52c567f67204b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f52c567f67204b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f52c567f67204b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f52c567f67204b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f52c567f67204b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f52c567f67204b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f52c567f67204b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f52c567f67204b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f52c567f67204b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f52c567f67204b6)]
    fn rust_9f52c567f67204b6(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f52c567f67204b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f52c567f67204b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F52C567F67204B6,
        GROUP_NAME,
        "count_rust_use_test_more_n_9f52c567f67204b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f52c567f67204b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f52c567f67204b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f52c567f67204b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f52c567f67204b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f52c567f67204b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f52c567f67204b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f52c567f67204b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f52c567f67204b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f52c567f67204b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f52c567f67204b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f52c567f67204b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f52c567f67204b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f52c567f67204b6)]
    fn reference_9f52c567f67204b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f52c567f67204b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08134a356d6b4b9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_08134A356D6B4B9E, GROUP_NAME, "count_rust_head_08134a356d6b4b9e")]
    #[bench::empty(args = (0usize), setup = setup_rust_08134a356d6b4b9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08134a356d6b4b9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08134a356d6b4b9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08134a356d6b4b9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08134a356d6b4b9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08134a356d6b4b9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08134a356d6b4b9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08134a356d6b4b9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08134a356d6b4b9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08134a356d6b4b9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08134a356d6b4b9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08134a356d6b4b9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08134a356d6b4b9e)]
    fn rust_08134a356d6b4b9e(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08134a356d6b4b9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08134a356d6b4b9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08134A356D6B4B9E,
        GROUP_NAME,
        "count_rust_head_08134a356d6b4b9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08134a356d6b4b9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08134a356d6b4b9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08134a356d6b4b9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08134a356d6b4b9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08134a356d6b4b9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08134a356d6b4b9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08134a356d6b4b9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08134a356d6b4b9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08134a356d6b4b9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08134a356d6b4b9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08134a356d6b4b9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08134a356d6b4b9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08134a356d6b4b9e)]
    fn reference_08134a356d6b4b9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08134a356d6b4b9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_454dff562a179dbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_454DFF562A179DBC,
        GROUP_NAME,
        "count_rust_figure_454dff562a179dbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_454dff562a179dbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_454dff562a179dbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_454dff562a179dbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_454dff562a179dbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_454dff562a179dbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_454dff562a179dbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_454dff562a179dbc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_454dff562a179dbc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_454dff562a179dbc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_454dff562a179dbc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_454dff562a179dbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_454dff562a179dbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_454dff562a179dbc)]
    fn rust_454dff562a179dbc(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_454dff562a179dbc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_454dff562a179dbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_454DFF562A179DBC,
        GROUP_NAME,
        "count_rust_figure_454dff562a179dbc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_454dff562a179dbc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_454dff562a179dbc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_454dff562a179dbc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_454dff562a179dbc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_454dff562a179dbc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_454dff562a179dbc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_454dff562a179dbc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_454dff562a179dbc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_454dff562a179dbc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_454dff562a179dbc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_454dff562a179dbc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_454dff562a179dbc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_454dff562a179dbc)]
    fn reference_454dff562a179dbc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_454dff562a179dbc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84412de446666905(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84412DE446666905,
        GROUP_NAME,
        "count_rust_pre_pre_84412de446666905"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84412de446666905)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84412de446666905)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84412de446666905)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84412de446666905)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84412de446666905)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84412de446666905)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84412de446666905)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84412de446666905)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84412de446666905)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84412de446666905)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84412de446666905)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84412de446666905)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84412de446666905)]
    fn rust_84412de446666905(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84412de446666905"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84412de446666905(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84412DE446666905,
        GROUP_NAME,
        "count_rust_pre_pre_84412de446666905"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84412de446666905)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84412de446666905)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84412de446666905)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84412de446666905)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84412de446666905)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84412de446666905)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84412de446666905)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84412de446666905)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84412de446666905)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84412de446666905)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84412de446666905)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84412de446666905)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84412de446666905)]
    fn reference_84412de446666905(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84412de446666905"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79caf70f0ebd7d16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79CAF70F0EBD7D16,
        GROUP_NAME,
        "count_rust_main_mycalc_s_s_79caf70f0ebd7d16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79caf70f0ebd7d16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79caf70f0ebd7d16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79caf70f0ebd7d16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79caf70f0ebd7d16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79caf70f0ebd7d16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79caf70f0ebd7d16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79caf70f0ebd7d16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79caf70f0ebd7d16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79caf70f0ebd7d16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79caf70f0ebd7d16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79caf70f0ebd7d16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79caf70f0ebd7d16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79caf70f0ebd7d16)]
    fn rust_79caf70f0ebd7d16(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79caf70f0ebd7d16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79caf70f0ebd7d16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79CAF70F0EBD7D16,
        GROUP_NAME,
        "count_rust_main_mycalc_s_s_79caf70f0ebd7d16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79caf70f0ebd7d16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79caf70f0ebd7d16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79caf70f0ebd7d16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79caf70f0ebd7d16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79caf70f0ebd7d16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79caf70f0ebd7d16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79caf70f0ebd7d16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79caf70f0ebd7d16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79caf70f0ebd7d16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79caf70f0ebd7d16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79caf70f0ebd7d16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79caf70f0ebd7d16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79caf70f0ebd7d16)]
    fn reference_79caf70f0ebd7d16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79caf70f0ebd7d16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7efe54327a937cbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EFE54327A937CBC,
        GROUP_NAME,
        "count_rust_main_myvar_s_s_7efe54327a937cbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7efe54327a937cbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7efe54327a937cbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7efe54327a937cbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7efe54327a937cbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7efe54327a937cbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7efe54327a937cbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7efe54327a937cbc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7efe54327a937cbc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7efe54327a937cbc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7efe54327a937cbc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7efe54327a937cbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7efe54327a937cbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7efe54327a937cbc)]
    fn rust_7efe54327a937cbc(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7efe54327a937cbc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7efe54327a937cbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EFE54327A937CBC,
        GROUP_NAME,
        "count_rust_main_myvar_s_s_7efe54327a937cbc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7efe54327a937cbc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7efe54327a937cbc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7efe54327a937cbc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7efe54327a937cbc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7efe54327a937cbc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7efe54327a937cbc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7efe54327a937cbc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7efe54327a937cbc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7efe54327a937cbc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7efe54327a937cbc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7efe54327a937cbc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7efe54327a937cbc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7efe54327a937cbc)]
    fn reference_7efe54327a937cbc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7efe54327a937cbc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dace40767d72f73d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DACE40767D72F73D,
        GROUP_NAME,
        "count_rust_main_mystat_s_s_dace40767d72f73d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dace40767d72f73d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dace40767d72f73d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dace40767d72f73d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dace40767d72f73d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dace40767d72f73d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dace40767d72f73d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dace40767d72f73d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dace40767d72f73d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dace40767d72f73d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dace40767d72f73d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dace40767d72f73d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dace40767d72f73d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dace40767d72f73d)]
    fn rust_dace40767d72f73d(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dace40767d72f73d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dace40767d72f73d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DACE40767D72F73D,
        GROUP_NAME,
        "count_rust_main_mystat_s_s_dace40767d72f73d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dace40767d72f73d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dace40767d72f73d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dace40767d72f73d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dace40767d72f73d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dace40767d72f73d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dace40767d72f73d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dace40767d72f73d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dace40767d72f73d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dace40767d72f73d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dace40767d72f73d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dace40767d72f73d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dace40767d72f73d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dace40767d72f73d)]
    fn reference_dace40767d72f73d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dace40767d72f73d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f44641964d14db8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F44641964D14DB8A,
        GROUP_NAME,
        "count_pcre_apple_s_tv_f44641964d14db8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f44641964d14db8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f44641964d14db8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f44641964d14db8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f44641964d14db8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f44641964d14db8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f44641964d14db8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f44641964d14db8a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f44641964d14db8a)]
    #[bench::space_run(args = (8usize), setup = setup_native_f44641964d14db8a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f44641964d14db8a)]
    #[bench::alternating(args = (10usize), setup = setup_native_f44641964d14db8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f44641964d14db8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f44641964d14db8a)]
    fn native_f44641964d14db8a(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f44641964d14db8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f44641964d14db8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F44641964D14DB8A,
        GROUP_NAME,
        "count_rust_apple_s_tv_f44641964d14db8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f44641964d14db8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f44641964d14db8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f44641964d14db8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f44641964d14db8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f44641964d14db8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f44641964d14db8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f44641964d14db8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f44641964d14db8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f44641964d14db8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f44641964d14db8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f44641964d14db8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f44641964d14db8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f44641964d14db8a)]
    fn rust_f44641964d14db8a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f44641964d14db8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f44641964d14db8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F44641964D14DB8A,
        GROUP_NAME,
        "count_rust_apple_s_tv_f44641964d14db8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f44641964d14db8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f44641964d14db8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f44641964d14db8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f44641964d14db8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f44641964d14db8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f44641964d14db8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f44641964d14db8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f44641964d14db8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f44641964d14db8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f44641964d14db8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f44641964d14db8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f44641964d14db8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f44641964d14db8a)]
    fn reference_f44641964d14db8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f44641964d14db8a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_12ca1beab3e7283d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_12CA1BEAB3E7283D, GROUP_NAME, "count_pcre_w_12ca1beab3e7283d")]
    #[bench::empty(args = (0usize), setup = setup_native_12ca1beab3e7283d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_12ca1beab3e7283d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_12ca1beab3e7283d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_12ca1beab3e7283d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_12ca1beab3e7283d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_12ca1beab3e7283d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_12ca1beab3e7283d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_12ca1beab3e7283d)]
    #[bench::space_run(args = (8usize), setup = setup_native_12ca1beab3e7283d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_12ca1beab3e7283d)]
    #[bench::alternating(args = (10usize), setup = setup_native_12ca1beab3e7283d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_12ca1beab3e7283d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_12ca1beab3e7283d)]
    fn native_12ca1beab3e7283d(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_12ca1beab3e7283d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12ca1beab3e7283d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_12CA1BEAB3E7283D, GROUP_NAME, "count_rust_w_12ca1beab3e7283d")]
    #[bench::empty(args = (0usize), setup = setup_rust_12ca1beab3e7283d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12ca1beab3e7283d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12ca1beab3e7283d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12ca1beab3e7283d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12ca1beab3e7283d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12ca1beab3e7283d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12ca1beab3e7283d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12ca1beab3e7283d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12ca1beab3e7283d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12ca1beab3e7283d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12ca1beab3e7283d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12ca1beab3e7283d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12ca1beab3e7283d)]
    fn rust_12ca1beab3e7283d(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12ca1beab3e7283d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12ca1beab3e7283d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12CA1BEAB3E7283D,
        GROUP_NAME,
        "count_rust_w_12ca1beab3e7283d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12ca1beab3e7283d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12ca1beab3e7283d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12ca1beab3e7283d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12ca1beab3e7283d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12ca1beab3e7283d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12ca1beab3e7283d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12ca1beab3e7283d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12ca1beab3e7283d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12ca1beab3e7283d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12ca1beab3e7283d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12ca1beab3e7283d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12ca1beab3e7283d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12ca1beab3e7283d)]
    fn reference_12ca1beab3e7283d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12ca1beab3e7283d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b0e15b5544d7879(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B0E15B5544D7879,
        GROUP_NAME,
        "count_pcre_snippet_d_4b0e15b5544d7879"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b0e15b5544d7879)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b0e15b5544d7879)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b0e15b5544d7879)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b0e15b5544d7879)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b0e15b5544d7879)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b0e15b5544d7879)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b0e15b5544d7879)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b0e15b5544d7879)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b0e15b5544d7879)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b0e15b5544d7879)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b0e15b5544d7879)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b0e15b5544d7879)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b0e15b5544d7879)]
    fn native_4b0e15b5544d7879(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b0e15b5544d7879"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b0e15b5544d7879(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B0E15B5544D7879,
        GROUP_NAME,
        "count_rust_snippet_d_4b0e15b5544d7879"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b0e15b5544d7879)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b0e15b5544d7879)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b0e15b5544d7879)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b0e15b5544d7879)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b0e15b5544d7879)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b0e15b5544d7879)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b0e15b5544d7879)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b0e15b5544d7879)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b0e15b5544d7879)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b0e15b5544d7879)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b0e15b5544d7879)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b0e15b5544d7879)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b0e15b5544d7879)]
    fn rust_4b0e15b5544d7879(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b0e15b5544d7879"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b0e15b5544d7879(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B0E15B5544D7879,
        GROUP_NAME,
        "count_rust_snippet_d_4b0e15b5544d7879"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b0e15b5544d7879)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b0e15b5544d7879)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b0e15b5544d7879)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b0e15b5544d7879)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b0e15b5544d7879)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b0e15b5544d7879)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b0e15b5544d7879)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b0e15b5544d7879)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b0e15b5544d7879)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b0e15b5544d7879)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b0e15b5544d7879)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b0e15b5544d7879)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b0e15b5544d7879)]
    fn reference_4b0e15b5544d7879(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b0e15b5544d7879"
        );
        std::hint::black_box(result)
    }
    fn setup_native_776a7bca0018a17a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_776A7BCA0018A17A,
        GROUP_NAME,
        "count_pcre_name_w_776a7bca0018a17a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_776a7bca0018a17a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_776a7bca0018a17a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_776a7bca0018a17a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_776a7bca0018a17a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_776a7bca0018a17a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_776a7bca0018a17a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_776a7bca0018a17a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_776a7bca0018a17a)]
    #[bench::space_run(args = (8usize), setup = setup_native_776a7bca0018a17a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_776a7bca0018a17a)]
    #[bench::alternating(args = (10usize), setup = setup_native_776a7bca0018a17a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_776a7bca0018a17a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_776a7bca0018a17a)]
    fn native_776a7bca0018a17a(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_776a7bca0018a17a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_776a7bca0018a17a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_776A7BCA0018A17A,
        GROUP_NAME,
        "count_rust_name_w_776a7bca0018a17a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_776a7bca0018a17a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_776a7bca0018a17a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_776a7bca0018a17a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_776a7bca0018a17a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_776a7bca0018a17a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_776a7bca0018a17a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_776a7bca0018a17a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_776a7bca0018a17a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_776a7bca0018a17a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_776a7bca0018a17a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_776a7bca0018a17a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_776a7bca0018a17a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_776a7bca0018a17a)]
    fn rust_776a7bca0018a17a(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_776a7bca0018a17a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_776a7bca0018a17a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_776A7BCA0018A17A,
        GROUP_NAME,
        "count_rust_name_w_776a7bca0018a17a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_776a7bca0018a17a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_776a7bca0018a17a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_776a7bca0018a17a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_776a7bca0018a17a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_776a7bca0018a17a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_776a7bca0018a17a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_776a7bca0018a17a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_776a7bca0018a17a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_776a7bca0018a17a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_776a7bca0018a17a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_776a7bca0018a17a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_776a7bca0018a17a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_776a7bca0018a17a)]
    fn reference_776a7bca0018a17a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_776a7bca0018a17a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7fb70b8238a1998d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7FB70B8238A1998D,
        GROUP_NAME,
        "count_pcre_n_72_7fb70b8238a1998d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7fb70b8238a1998d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7fb70b8238a1998d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7fb70b8238a1998d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7fb70b8238a1998d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7fb70b8238a1998d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7fb70b8238a1998d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7fb70b8238a1998d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7fb70b8238a1998d)]
    #[bench::space_run(args = (8usize), setup = setup_native_7fb70b8238a1998d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7fb70b8238a1998d)]
    #[bench::alternating(args = (10usize), setup = setup_native_7fb70b8238a1998d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7fb70b8238a1998d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7fb70b8238a1998d)]
    fn native_7fb70b8238a1998d(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7fb70b8238a1998d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fb70b8238a1998d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7FB70B8238A1998D, GROUP_NAME, "count_rust_n_72_7fb70b8238a1998d")]
    #[bench::empty(args = (0usize), setup = setup_rust_7fb70b8238a1998d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fb70b8238a1998d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fb70b8238a1998d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fb70b8238a1998d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fb70b8238a1998d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fb70b8238a1998d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fb70b8238a1998d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fb70b8238a1998d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fb70b8238a1998d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fb70b8238a1998d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fb70b8238a1998d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fb70b8238a1998d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fb70b8238a1998d)]
    fn rust_7fb70b8238a1998d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fb70b8238a1998d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fb70b8238a1998d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FB70B8238A1998D,
        GROUP_NAME,
        "count_rust_n_72_7fb70b8238a1998d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fb70b8238a1998d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fb70b8238a1998d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fb70b8238a1998d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fb70b8238a1998d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fb70b8238a1998d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fb70b8238a1998d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fb70b8238a1998d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fb70b8238a1998d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fb70b8238a1998d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fb70b8238a1998d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fb70b8238a1998d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fb70b8238a1998d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fb70b8238a1998d)]
    fn reference_7fb70b8238a1998d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fb70b8238a1998d"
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
                criterion::BenchmarkId::new(RUST_1D1A1550F2DC8666.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d1a1550f2dc8666(regime);
                    bencher.iter(|| rust_1d1a1550f2dc8666(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D1A1550F2DC8666.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d1a1550f2dc8666(regime);
                    bencher.iter(|| reference_1d1a1550f2dc8666(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A7555BA7181761A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a7555ba7181761a(regime);
                    bencher.iter(|| native_0a7555ba7181761a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A7555BA7181761A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a7555ba7181761a(regime);
                    bencher.iter(|| rust_0a7555ba7181761a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A7555BA7181761A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a7555ba7181761a(regime);
                    bencher.iter(|| reference_0a7555ba7181761a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_440E7A7FF708E6FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_440e7a7ff708e6fd(regime);
                    bencher.iter(|| native_440e7a7ff708e6fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_440E7A7FF708E6FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_440e7a7ff708e6fd(regime);
                    bencher.iter(|| rust_440e7a7ff708e6fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_440E7A7FF708E6FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_440e7a7ff708e6fd(regime);
                    bencher.iter(|| reference_440e7a7ff708e6fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C27166DA446421B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c27166da446421b(regime);
                    bencher.iter(|| native_8c27166da446421b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C27166DA446421B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c27166da446421b(regime);
                    bencher.iter(|| rust_8c27166da446421b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C27166DA446421B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c27166da446421b(regime);
                    bencher.iter(|| reference_8c27166da446421b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8041DB3B9CD746F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8041db3b9cd746f(regime);
                    bencher.iter(|| native_b8041db3b9cd746f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8041DB3B9CD746F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8041db3b9cd746f(regime);
                    bencher.iter(|| rust_b8041db3b9cd746f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8041DB3B9CD746F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8041db3b9cd746f(regime);
                    bencher.iter(|| reference_b8041db3b9cd746f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A941C81EE3C0BDAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a941c81ee3c0bdad(regime);
                    bencher.iter(|| native_a941c81ee3c0bdad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A941C81EE3C0BDAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a941c81ee3c0bdad(regime);
                    bencher.iter(|| rust_a941c81ee3c0bdad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A941C81EE3C0BDAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a941c81ee3c0bdad(regime);
                    bencher.iter(|| reference_a941c81ee3c0bdad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AB4C972265750E93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ab4c972265750e93(regime);
                    bencher.iter(|| native_ab4c972265750e93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB4C972265750E93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab4c972265750e93(regime);
                    bencher.iter(|| rust_ab4c972265750e93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB4C972265750E93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab4c972265750e93(regime);
                    bencher.iter(|| reference_ab4c972265750e93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D2ED0048B3D8A56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d2ed0048b3d8a56(regime);
                    bencher.iter(|| native_9d2ed0048b3d8a56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D2ED0048B3D8A56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d2ed0048b3d8a56(regime);
                    bencher.iter(|| rust_9d2ed0048b3d8a56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D2ED0048B3D8A56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d2ed0048b3d8a56(regime);
                    bencher.iter(|| reference_9d2ed0048b3d8a56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1EFAF65128173215.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1efaf65128173215(regime);
                    bencher.iter(|| native_1efaf65128173215(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EFAF65128173215.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1efaf65128173215(regime);
                    bencher.iter(|| rust_1efaf65128173215(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EFAF65128173215.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1efaf65128173215(regime);
                    bencher.iter(|| reference_1efaf65128173215(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA236C47AE77E89E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da236c47ae77e89e(regime);
                    bencher.iter(|| native_da236c47ae77e89e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA236C47AE77E89E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da236c47ae77e89e(regime);
                    bencher.iter(|| rust_da236c47ae77e89e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA236C47AE77E89E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da236c47ae77e89e(regime);
                    bencher.iter(|| reference_da236c47ae77e89e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F2445AA82E41DD0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f2445aa82e41dd0c(regime);
                    bencher.iter(|| native_f2445aa82e41dd0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2445AA82E41DD0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2445aa82e41dd0c(regime);
                    bencher.iter(|| rust_f2445aa82e41dd0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2445AA82E41DD0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2445aa82e41dd0c(regime);
                    bencher.iter(|| reference_f2445aa82e41dd0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CE4824880AC9A93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ce4824880ac9a93(regime);
                    bencher.iter(|| rust_1ce4824880ac9a93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CE4824880AC9A93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ce4824880ac9a93(regime);
                    bencher.iter(|| reference_1ce4824880ac9a93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5BBBD280F0713F04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5bbbd280f0713f04(regime);
                    bencher.iter(|| native_5bbbd280f0713f04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BBBD280F0713F04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bbbd280f0713f04(regime);
                    bencher.iter(|| rust_5bbbd280f0713f04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BBBD280F0713F04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bbbd280f0713f04(regime);
                    bencher.iter(|| reference_5bbbd280f0713f04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_539546407215A8B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_539546407215a8b3(regime);
                    bencher.iter(|| rust_539546407215a8b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_539546407215A8B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_539546407215a8b3(regime);
                    bencher.iter(|| reference_539546407215a8b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7161FD9437F2050F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7161fd9437f2050f(regime);
                    bencher.iter(|| rust_7161fd9437f2050f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7161FD9437F2050F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7161fd9437f2050f(regime);
                    bencher.iter(|| reference_7161fd9437f2050f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C0CE7F55FCC8F512.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c0ce7f55fcc8f512(regime);
                    bencher.iter(|| native_c0ce7f55fcc8f512(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0CE7F55FCC8F512.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0ce7f55fcc8f512(regime);
                    bencher.iter(|| rust_c0ce7f55fcc8f512(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0CE7F55FCC8F512.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0ce7f55fcc8f512(regime);
                    bencher.iter(|| reference_c0ce7f55fcc8f512(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3AA3707B41A4D6CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3aa3707b41a4d6cb(regime);
                    bencher.iter(|| native_3aa3707b41a4d6cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AA3707B41A4D6CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3aa3707b41a4d6cb(regime);
                    bencher.iter(|| rust_3aa3707b41a4d6cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AA3707B41A4D6CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3aa3707b41a4d6cb(regime);
                    bencher.iter(|| reference_3aa3707b41a4d6cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_83363BA4822DC2BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_83363ba4822dc2ba(regime);
                    bencher.iter(|| native_83363ba4822dc2ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83363BA4822DC2BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83363ba4822dc2ba(regime);
                    bencher.iter(|| rust_83363ba4822dc2ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83363BA4822DC2BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83363ba4822dc2ba(regime);
                    bencher.iter(|| reference_83363ba4822dc2ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A74A5144E5C41AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a74a5144e5c41aa(regime);
                    bencher.iter(|| rust_4a74a5144e5c41aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A74A5144E5C41AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a74a5144e5c41aa(regime);
                    bencher.iter(|| reference_4a74a5144e5c41aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16423787EE6D5118.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16423787ee6d5118(regime);
                    bencher.iter(|| rust_16423787ee6d5118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16423787EE6D5118.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16423787ee6d5118(regime);
                    bencher.iter(|| reference_16423787ee6d5118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F52C567F67204B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f52c567f67204b6(regime);
                    bencher.iter(|| rust_9f52c567f67204b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F52C567F67204B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f52c567f67204b6(regime);
                    bencher.iter(|| reference_9f52c567f67204b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08134A356D6B4B9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08134a356d6b4b9e(regime);
                    bencher.iter(|| rust_08134a356d6b4b9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08134A356D6B4B9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08134a356d6b4b9e(regime);
                    bencher.iter(|| reference_08134a356d6b4b9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_454DFF562A179DBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_454dff562a179dbc(regime);
                    bencher.iter(|| rust_454dff562a179dbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_454DFF562A179DBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_454dff562a179dbc(regime);
                    bencher.iter(|| reference_454dff562a179dbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84412DE446666905.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84412de446666905(regime);
                    bencher.iter(|| rust_84412de446666905(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84412DE446666905.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84412de446666905(regime);
                    bencher.iter(|| reference_84412de446666905(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79CAF70F0EBD7D16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79caf70f0ebd7d16(regime);
                    bencher.iter(|| rust_79caf70f0ebd7d16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79CAF70F0EBD7D16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79caf70f0ebd7d16(regime);
                    bencher.iter(|| reference_79caf70f0ebd7d16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EFE54327A937CBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7efe54327a937cbc(regime);
                    bencher.iter(|| rust_7efe54327a937cbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EFE54327A937CBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7efe54327a937cbc(regime);
                    bencher.iter(|| reference_7efe54327a937cbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DACE40767D72F73D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dace40767d72f73d(regime);
                    bencher.iter(|| rust_dace40767d72f73d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DACE40767D72F73D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dace40767d72f73d(regime);
                    bencher.iter(|| reference_dace40767d72f73d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F44641964D14DB8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f44641964d14db8a(regime);
                    bencher.iter(|| native_f44641964d14db8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F44641964D14DB8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f44641964d14db8a(regime);
                    bencher.iter(|| rust_f44641964d14db8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F44641964D14DB8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f44641964d14db8a(regime);
                    bencher.iter(|| reference_f44641964d14db8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_12CA1BEAB3E7283D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_12ca1beab3e7283d(regime);
                    bencher.iter(|| native_12ca1beab3e7283d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12CA1BEAB3E7283D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12ca1beab3e7283d(regime);
                    bencher.iter(|| rust_12ca1beab3e7283d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12CA1BEAB3E7283D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12ca1beab3e7283d(regime);
                    bencher.iter(|| reference_12ca1beab3e7283d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B0E15B5544D7879.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b0e15b5544d7879(regime);
                    bencher.iter(|| native_4b0e15b5544d7879(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B0E15B5544D7879.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b0e15b5544d7879(regime);
                    bencher.iter(|| rust_4b0e15b5544d7879(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B0E15B5544D7879.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b0e15b5544d7879(regime);
                    bencher.iter(|| reference_4b0e15b5544d7879(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_776A7BCA0018A17A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_776a7bca0018a17a(regime);
                    bencher.iter(|| native_776a7bca0018a17a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_776A7BCA0018A17A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_776a7bca0018a17a(regime);
                    bencher.iter(|| rust_776a7bca0018a17a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_776A7BCA0018A17A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_776a7bca0018a17a(regime);
                    bencher.iter(|| reference_776a7bca0018a17a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7FB70B8238A1998D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7fb70b8238a1998d(regime);
                    bencher.iter(|| native_7fb70b8238a1998d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FB70B8238A1998D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fb70b8238a1998d(regime);
                    bencher.iter(|| rust_7fb70b8238a1998d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FB70B8238A1998D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fb70b8238a1998d(regime);
                    bencher.iter(|| reference_7fb70b8238a1998d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_1D1A1550F2DC8666 , REFERENCE_1D1A1550F2DC8666 , NATIVE_0A7555BA7181761A , RUST_0A7555BA7181761A , REFERENCE_0A7555BA7181761A , NATIVE_440E7A7FF708E6FD , RUST_440E7A7FF708E6FD , REFERENCE_440E7A7FF708E6FD , NATIVE_8C27166DA446421B , RUST_8C27166DA446421B , REFERENCE_8C27166DA446421B , NATIVE_B8041DB3B9CD746F , RUST_B8041DB3B9CD746F , REFERENCE_B8041DB3B9CD746F , NATIVE_A941C81EE3C0BDAD , RUST_A941C81EE3C0BDAD , REFERENCE_A941C81EE3C0BDAD , NATIVE_AB4C972265750E93 , RUST_AB4C972265750E93 , REFERENCE_AB4C972265750E93 , NATIVE_9D2ED0048B3D8A56 , RUST_9D2ED0048B3D8A56 , REFERENCE_9D2ED0048B3D8A56 , NATIVE_1EFAF65128173215 , RUST_1EFAF65128173215 , REFERENCE_1EFAF65128173215 , NATIVE_DA236C47AE77E89E , RUST_DA236C47AE77E89E , REFERENCE_DA236C47AE77E89E , NATIVE_F2445AA82E41DD0C , RUST_F2445AA82E41DD0C , REFERENCE_F2445AA82E41DD0C , RUST_1CE4824880AC9A93 , REFERENCE_1CE4824880AC9A93 , NATIVE_5BBBD280F0713F04 , RUST_5BBBD280F0713F04 , REFERENCE_5BBBD280F0713F04 , RUST_539546407215A8B3 , REFERENCE_539546407215A8B3 , RUST_7161FD9437F2050F , REFERENCE_7161FD9437F2050F , NATIVE_C0CE7F55FCC8F512 , RUST_C0CE7F55FCC8F512 , REFERENCE_C0CE7F55FCC8F512 , NATIVE_3AA3707B41A4D6CB , RUST_3AA3707B41A4D6CB , REFERENCE_3AA3707B41A4D6CB , NATIVE_83363BA4822DC2BA , RUST_83363BA4822DC2BA , REFERENCE_83363BA4822DC2BA , RUST_4A74A5144E5C41AA , REFERENCE_4A74A5144E5C41AA , RUST_16423787EE6D5118 , REFERENCE_16423787EE6D5118 , RUST_9F52C567F67204B6 , REFERENCE_9F52C567F67204B6 , RUST_08134A356D6B4B9E , REFERENCE_08134A356D6B4B9E , RUST_454DFF562A179DBC , REFERENCE_454DFF562A179DBC , RUST_84412DE446666905 , REFERENCE_84412DE446666905 , RUST_79CAF70F0EBD7D16 , REFERENCE_79CAF70F0EBD7D16 , RUST_7EFE54327A937CBC , REFERENCE_7EFE54327A937CBC , RUST_DACE40767D72F73D , REFERENCE_DACE40767D72F73D , NATIVE_F44641964D14DB8A , RUST_F44641964D14DB8A , REFERENCE_F44641964D14DB8A , NATIVE_12CA1BEAB3E7283D , RUST_12CA1BEAB3E7283D , REFERENCE_12CA1BEAB3E7283D , NATIVE_4B0E15B5544D7879 , RUST_4B0E15B5544D7879 , REFERENCE_4B0E15B5544D7879 , NATIVE_776A7BCA0018A17A , RUST_776A7BCA0018A17A , REFERENCE_776A7BCA0018A17A , NATIVE_7FB70B8238A1998D , RUST_7FB70B8238A1998D , REFERENCE_7FB70B8238A1998D] , } , } ,);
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
