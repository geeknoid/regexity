//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_lookahead_004";
regexity::regex!(
    Native0,
    "^([\\s(])*SELECT(\\s+DISTINCT)?(?!\\s*TOP\\s*\\()",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "^(\\s*)([a-z_]+)(?=\\s)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "^(TIP|IMPORTANT|CAUTION|WARNING|NOTE|INFO|TODO)[.:](.*?)(\\n(?=\\n)|\\Z)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "^- Fix(?= #\\d+(, #\\d+)*: )", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "^--([^='\"><|`]+)(?:=([^=|`]+)|(?!license))",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "^/\\*\\*?\\s*(?!\\s)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "^==(?=\\S)(.+?)==", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "^[\\-+]?P(?=\\w*(?:\\d|%\\w))(?:\\d+Y|%[yY]Y)?(?:\\d+M|%[mM]M)?(?:\\d+W|%[wW]W)?(?:\\d+D|%[dD]D)?(?:T(?:\\d+H|[hH]H)?(?:\\d+M|[iI]M)?(?:\\d+S|[sS]S)?)?$",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "^[^.]+\\.(?![^.]+$)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "^\\+(?!.*@deprecated).*EntityRepository",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "^\\S+(?=\\s|$)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "^\\s*(([a-z0-9_]+|`[a-z0-9_]+`)(\\s+(ASC|DESC))?\\s*(,\\s*(?=[a-z0-9_`])|$))+$",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "^\\s*([\\w.$]+:(?!=)|[0-9.]+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "^\\s*([a-zA-Z][a-zA-Z0-9_]*)\\s*(#)(?=\\s*\\()",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "^\\w(?:(?!\\/\\.{0,2}\\/)[\\w\\/\\-\\.])*$",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "^P(?!$)(?:\\d+(?:\\.\\d+)?Y)?(?:\\d+(?:\\.\\d+)?M)?(?:\\d+(?:\\.\\d+)?W)?(?:\\d+(?:\\.\\d+)?D)?(?:T(?=\\d)(?:\\d+(?:\\.\\d+)?H)?(?:\\d+(?:\\.\\d+)?M)?(?:\\d+(?:\\.\\d+)?S)?)?$",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "^~(?!~)([^~\\s]+)~", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "https://.*github.+/archive/(?![a-fA-F0-9]{40})(?!refs/(tags|heads)/)(.*)\\.tar\\.gz$",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "url\\((?!data:image)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "url\\(\\s*(['\"]?)(?![a-z]+:|\\/+)([^'\")]+)(['\"]?)\\s*\\)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "url\\(\\s*['\"]?(?![a-z]+:|\\/+|#|%23)([^'\")]+)['\"]?\\s*\\)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
static ENTRIES: [support::Entry; 21usize] = [
    support::Entry {
        local: 0usize,
        index: 9729usize,
        id: "fab192ee19acbe19",
        pattern: "^([\\s(])*SELECT(\\s+DISTINCT)?(?!\\s*TOP\\s*\\()",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/mssql/QueryBuilder.php",
        dialect: "pcre",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^([\\s(])*SELECT(\\s+DISTINCT)?(?!\\s*TOP\\s*\\()\n                                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 10036usize,
        id: "eeacb27153517112",
        pattern: "^(\\s*)([a-z_]+)(?=\\s)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/MinecraftCommands/syntax-mcfunction/blob/cb179b5cad5d5add8557f32bc77f2a714f409879/mcfunction.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_1),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(\\s*)([a-z_]+)(?=\\s)\n                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 9603usize,
        id: "44cbf20f229385da",
        pattern: "^(TIP|IMPORTANT|CAUTION|WARNING|NOTE|INFO|TODO)[.:](.*?)(\\n(?=\\n)|\\Z)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/guides/rails_guides/markdown/renderer.rb",
        dialect: "pcre",
        native: Some(native_count_2),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(TIP|IMPORTANT|CAUTION|WARNING|NOTE|INFO|TODO)[.:](.*?)(\\n(?=\\n)|\\Z)\n                                                               ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 10292usize,
        id: "4b01e1f7dbcdc8d3",
        pattern: "^- Fix(?= #\\d+(, #\\d+)*: )",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/build/controllers/ReleaseController.php",
        dialect: "pcre",
        native: Some(native_count_3),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^- Fix(?= #\\d+(, #\\d+)*: )\n          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 10307usize,
        id: "a4e67f9eba83d8c7",
        pattern: "^--([^='\"><|`]+)(?:=([^=|`]+)|(?!license))",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/install-dev/classes/datas.php",
        dialect: "pcre",
        native: Some(native_count_4),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^--([^='\"><|`]+)(?:=([^=|`]+)|(?!license))\n                                  ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 10456usize,
        id: "61ff327c37c76d04",
        pattern: "^/\\*\\*?\\s*(?!\\s)",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/lib/PhpParser/Comment.php",
        dialect: "pcre",
        native: Some(native_count_5),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^/\\*\\*?\\s*(?!\\s)\n              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 10609usize,
        id: "9cee53722c278430",
        pattern: "^==(?=\\S)(.+?)==",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Markdown/ParsedownGravTrait.php",
        dialect: "pcre",
        native: Some(native_count_6),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^==(?=\\S)(.+?)==\n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 11231usize,
        id: "bfddcf11ec54c5e1",
        pattern: "^[\\-+]?P(?=\\w*(?:\\d|%\\w))(?:\\d+Y|%[yY]Y)?(?:\\d+M|%[mM]M)?(?:\\d+W|%[wW]W)?(?:\\d+D|%[dD]D)?(?:T(?:\\d+H|[hH]H)?(?:\\d+M|[iI]M)?(?:\\d+S|[sS]S)?)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Serializer/Normalizer/DateIntervalNormalizer.php",
        dialect: "pcre",
        native: Some(native_count_7),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^[\\-+]?P(?=\\w*(?:\\d|%\\w))(?:\\d+Y|%[yY]Y)?(?:\\d+M|%[mM]M)?(?:\\d+W|%[wW]W)?(?:\\d+D|%[dD]D)?(?:T(?:\\d+H|[hH]H)?(?:\\d+M|[iI]M)?(?:\\d+S|[sS]S)?)?$\n            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 11345usize,
        id: "5a0ea40a637561ee",
        pattern: "^[^.]+\\.(?![^.]+$)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
        dialect: "pcre",
        native: Some(native_count_8),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^[^.]+\\.(?![^.]+$)\n            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 11762usize,
        id: "8c6aaf4e911eac9f",
        pattern: "^\\+(?!.*@deprecated).*EntityRepository",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/Danger/Rules/EntityRepositoryInFrontendLayer.php",
        dialect: "pcre",
        native: Some(native_count_9),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^\\+(?!.*@deprecated).*EntityRepository\n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 11869usize,
        id: "6dd7b93eca2ad08d",
        pattern: "^\\S+(?=\\s|$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/mixin/line_length_help.rb",
        dialect: "pcre",
        native: Some(native_count_10),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^\\S+(?=\\s|$)\n        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 12041usize,
        id: "2d0156d919a9d0b7",
        pattern: "^\\s*(([a-z0-9_]+|`[a-z0-9_]+`)(\\s+(ASC|DESC))?\\s*(,\\s*(?=[a-z0-9_`])|$))+$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
        dialect: "pcre",
        native: Some(native_count_11),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^\\s*(([a-z0-9_]+|`[a-z0-9_]+`)(\\s+(ASC|DESC))?\\s*(,\\s*(?=[a-z0-9_`])|$))+$\n                                                          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 12083usize,
        id: "f6224b4df8862b94",
        pattern: "^\\s*([\\w.$]+:(?!=)|[0-9.]+)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/mvextensions/mvbasic/blob/eabc68942a32b6420b832145f2defdff4ed6dff9/Syntaxes/QM.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_12),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^\\s*([\\w.$]+:(?!=)|[0-9.]+)\n                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 12088usize,
        id: "15a7e417f529e647",
        pattern: "^\\s*([a-zA-Z][a-zA-Z0-9_]*)\\s*(#)(?=\\s*\\()",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Digital-EDA/Digital-IDE/blob/a2ac69c5c589929ca92d5b50a6f3c44535a394bb/syntaxes/vvp.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_13),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^\\s*([a-zA-Z][a-zA-Z0-9_]*)\\s*(#)(?=\\s*\\()\n                                     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 12296usize,
        id: "c83d3e95e4d253fc",
        pattern: "^\\w(?:(?!\\/\\.{0,2}\\/)[\\w\\/\\-\\.])*$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/web/ViewAction.php",
        dialect: "pcre",
        native: Some(native_count_14),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^\\w(?:(?!\\/\\.{0,2}\\/)[\\w\\/\\-\\.])*$\n          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 14506usize,
        id: "aa1b5c2092aa1e39",
        pattern: "^P(?!$)(?:\\d+(?:\\.\\d+)?Y)?(?:\\d+(?:\\.\\d+)?M)?(?:\\d+(?:\\.\\d+)?W)?(?:\\d+(?:\\.\\d+)?D)?(?:T(?=\\d)(?:\\d+(?:\\.\\d+)?H)?(?:\\d+(?:\\.\\d+)?M)?(?:\\d+(?:\\.\\d+)?S)?)?$",
        engine: "Rust fancy-regex",
        url: "https://github.com/kcl-lang/kcl/blob/845416d8b639fd9d7c0953acad05e196fd9ed117/crates/runtime/src/datetime/mod.rs#L177",
        dialect: "pcre",
        native: Some(native_count_15),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^P(?!$)(?:\\d+(?:\\.\\d+)?Y)?(?:\\d+(?:\\.\\d+)?M)?(?:\\d+(?:\\.\\d+)?W)?(?:\\d+(?:\\.\\d+)?D)?(?:T(?=\\d)(?:\\d+(?:\\.\\d+)?H)?(?:\\d+(?:\\.\\d+)?M)?(?:\\d+(?:\\.\\d+)?S)?)?$\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 12969usize,
        id: "5869a5789f241019",
        pattern: "^~(?!~)([^~\\s]+)~",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Markdown/ParsedownGravTrait.php",
        dialect: "pcre",
        native: Some(native_count_16),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^~(?!~)([^~\\s]+)~\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 13385usize,
        id: "551ab4e14ee0febc",
        pattern: "https://.*github.+/archive/(?![a-fA-F0-9]{40})(?!refs/(tags|heads)/)(.*)\\.tar\\.gz$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
        dialect: "pcre",
        native: Some(native_count_17),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    https://.*github.+/archive/(?![a-fA-F0-9]{40})(?!refs/(tags|heads)/)(.*)\\.tar\\.gz$\n                               ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 13849usize,
        id: "32d763ba7fcc5a90",
        pattern: "url\\((?!data:image)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/index.php",
        dialect: "pcre",
        native: Some(native_count_18),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    url\\((?!data:image)\n         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 13856usize,
        id: "4785f0986ea7ea57",
        pattern: "url\\(\\s*(['\"]?)(?![a-z]+:|\\/+)([^'\")]+)(['\"]?)\\s*\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Asset/CssOptimizer.php",
        dialect: "pcre",
        native: Some(native_count_19),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    url\\(\\s*(['\"]?)(?![a-z]+:|\\/+)([^'\")]+)(['\"]?)\\s*\\)\n                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 13858usize,
        id: "83da743b0bb228cc",
        pattern: "url\\(\\s*['\"]?(?![a-z]+:|\\/+|#|%23)([^'\")]+)['\"]?\\s*\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Asset/CssOptimizer.php",
        dialect: "pcre",
        native: Some(native_count_20),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    url\\(\\s*['\"]?(?![a-z]+:|\\/+|#|%23)([^'\")]+)['\"]?\\s*\\)\n                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_fab192ee19acbe19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FAB192EE19ACBE19,
        GROUP_NAME,
        "count_pcre_s_select_s_distinct_fab192ee19acbe19"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fab192ee19acbe19)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fab192ee19acbe19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fab192ee19acbe19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fab192ee19acbe19)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fab192ee19acbe19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fab192ee19acbe19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fab192ee19acbe19)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fab192ee19acbe19)]
    #[bench::space_run(args = (8usize), setup = setup_native_fab192ee19acbe19)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fab192ee19acbe19)]
    #[bench::alternating(args = (10usize), setup = setup_native_fab192ee19acbe19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fab192ee19acbe19)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fab192ee19acbe19)]
    fn native_fab192ee19acbe19(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fab192ee19acbe19"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eeacb27153517112(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EEACB27153517112,
        GROUP_NAME,
        "count_pcre_s_a_z_s_eeacb27153517112"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eeacb27153517112)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eeacb27153517112)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eeacb27153517112)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eeacb27153517112)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eeacb27153517112)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eeacb27153517112)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eeacb27153517112)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eeacb27153517112)]
    #[bench::space_run(args = (8usize), setup = setup_native_eeacb27153517112)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eeacb27153517112)]
    #[bench::alternating(args = (10usize), setup = setup_native_eeacb27153517112)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eeacb27153517112)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eeacb27153517112)]
    fn native_eeacb27153517112(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eeacb27153517112"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44cbf20f229385da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44CBF20F229385DA,
        GROUP_NAME,
        "count_pcre_tip_important_caution_warnin_44cbf20f229385da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44cbf20f229385da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44cbf20f229385da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44cbf20f229385da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44cbf20f229385da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44cbf20f229385da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44cbf20f229385da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44cbf20f229385da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44cbf20f229385da)]
    #[bench::space_run(args = (8usize), setup = setup_native_44cbf20f229385da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44cbf20f229385da)]
    #[bench::alternating(args = (10usize), setup = setup_native_44cbf20f229385da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44cbf20f229385da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44cbf20f229385da)]
    fn native_44cbf20f229385da(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44cbf20f229385da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b01e1f7dbcdc8d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B01E1F7DBCDC8D3,
        GROUP_NAME,
        "count_pcre_fix_d_d_4b01e1f7dbcdc8d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b01e1f7dbcdc8d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b01e1f7dbcdc8d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b01e1f7dbcdc8d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b01e1f7dbcdc8d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b01e1f7dbcdc8d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b01e1f7dbcdc8d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b01e1f7dbcdc8d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b01e1f7dbcdc8d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b01e1f7dbcdc8d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b01e1f7dbcdc8d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b01e1f7dbcdc8d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b01e1f7dbcdc8d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b01e1f7dbcdc8d3)]
    fn native_4b01e1f7dbcdc8d3(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b01e1f7dbcdc8d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a4e67f9eba83d8c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A4E67F9EBA83D8C7,
        GROUP_NAME,
        "count_pcre_license_a4e67f9eba83d8c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a4e67f9eba83d8c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a4e67f9eba83d8c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a4e67f9eba83d8c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a4e67f9eba83d8c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a4e67f9eba83d8c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a4e67f9eba83d8c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a4e67f9eba83d8c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a4e67f9eba83d8c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_a4e67f9eba83d8c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a4e67f9eba83d8c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_a4e67f9eba83d8c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a4e67f9eba83d8c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a4e67f9eba83d8c7)]
    fn native_a4e67f9eba83d8c7(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a4e67f9eba83d8c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_61ff327c37c76d04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_61FF327C37C76D04, GROUP_NAME, "count_pcre_s_s_61ff327c37c76d04")]
    #[bench::empty(args = (0usize), setup = setup_native_61ff327c37c76d04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_61ff327c37c76d04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_61ff327c37c76d04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_61ff327c37c76d04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_61ff327c37c76d04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_61ff327c37c76d04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_61ff327c37c76d04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_61ff327c37c76d04)]
    #[bench::space_run(args = (8usize), setup = setup_native_61ff327c37c76d04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_61ff327c37c76d04)]
    #[bench::alternating(args = (10usize), setup = setup_native_61ff327c37c76d04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_61ff327c37c76d04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_61ff327c37c76d04)]
    fn native_61ff327c37c76d04(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_61ff327c37c76d04"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9cee53722c278430(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_9CEE53722C278430, GROUP_NAME, "count_pcre_s_9cee53722c278430")]
    #[bench::empty(args = (0usize), setup = setup_native_9cee53722c278430)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9cee53722c278430)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9cee53722c278430)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9cee53722c278430)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9cee53722c278430)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9cee53722c278430)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9cee53722c278430)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9cee53722c278430)]
    #[bench::space_run(args = (8usize), setup = setup_native_9cee53722c278430)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9cee53722c278430)]
    #[bench::alternating(args = (10usize), setup = setup_native_9cee53722c278430)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9cee53722c278430)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9cee53722c278430)]
    fn native_9cee53722c278430(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9cee53722c278430"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bfddcf11ec54c5e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BFDDCF11EC54C5E1,
        GROUP_NAME,
        "count_pcre_p_w_d_w_bfddcf11ec54c5e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bfddcf11ec54c5e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bfddcf11ec54c5e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bfddcf11ec54c5e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bfddcf11ec54c5e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bfddcf11ec54c5e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bfddcf11ec54c5e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bfddcf11ec54c5e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bfddcf11ec54c5e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_bfddcf11ec54c5e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bfddcf11ec54c5e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_bfddcf11ec54c5e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bfddcf11ec54c5e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bfddcf11ec54c5e1)]
    fn native_bfddcf11ec54c5e1(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bfddcf11ec54c5e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a0ea40a637561ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A0EA40A637561EE,
        GROUP_NAME,
        "count_pcre_pattern_5a0ea40a637561ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a0ea40a637561ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a0ea40a637561ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a0ea40a637561ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a0ea40a637561ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a0ea40a637561ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a0ea40a637561ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a0ea40a637561ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a0ea40a637561ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a0ea40a637561ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a0ea40a637561ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a0ea40a637561ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a0ea40a637561ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a0ea40a637561ee)]
    fn native_5a0ea40a637561ee(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a0ea40a637561ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c6aaf4e911eac9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C6AAF4E911EAC9F,
        GROUP_NAME,
        "count_pcre_deprecated_entityrepository_8c6aaf4e911eac9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c6aaf4e911eac9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c6aaf4e911eac9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c6aaf4e911eac9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c6aaf4e911eac9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c6aaf4e911eac9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c6aaf4e911eac9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c6aaf4e911eac9f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c6aaf4e911eac9f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c6aaf4e911eac9f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c6aaf4e911eac9f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c6aaf4e911eac9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c6aaf4e911eac9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c6aaf4e911eac9f)]
    fn native_8c6aaf4e911eac9f(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c6aaf4e911eac9f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6dd7b93eca2ad08d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6DD7B93ECA2AD08D, GROUP_NAME, "count_pcre_s_s_6dd7b93eca2ad08d")]
    #[bench::empty(args = (0usize), setup = setup_native_6dd7b93eca2ad08d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6dd7b93eca2ad08d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6dd7b93eca2ad08d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6dd7b93eca2ad08d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6dd7b93eca2ad08d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6dd7b93eca2ad08d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6dd7b93eca2ad08d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6dd7b93eca2ad08d)]
    #[bench::space_run(args = (8usize), setup = setup_native_6dd7b93eca2ad08d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6dd7b93eca2ad08d)]
    #[bench::alternating(args = (10usize), setup = setup_native_6dd7b93eca2ad08d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6dd7b93eca2ad08d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6dd7b93eca2ad08d)]
    fn native_6dd7b93eca2ad08d(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6dd7b93eca2ad08d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d0156d919a9d0b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D0156D919A9D0B7,
        GROUP_NAME,
        "count_pcre_s_a_z0_9_2d0156d919a9d0b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d0156d919a9d0b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d0156d919a9d0b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d0156d919a9d0b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d0156d919a9d0b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d0156d919a9d0b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d0156d919a9d0b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d0156d919a9d0b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d0156d919a9d0b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d0156d919a9d0b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d0156d919a9d0b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d0156d919a9d0b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d0156d919a9d0b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d0156d919a9d0b7)]
    fn native_2d0156d919a9d0b7(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d0156d919a9d0b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6224b4df8862b94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6224B4DF8862B94,
        GROUP_NAME,
        "count_pcre_s_w_0_9_f6224b4df8862b94"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6224b4df8862b94)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6224b4df8862b94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6224b4df8862b94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6224b4df8862b94)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6224b4df8862b94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6224b4df8862b94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6224b4df8862b94)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6224b4df8862b94)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6224b4df8862b94)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6224b4df8862b94)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6224b4df8862b94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6224b4df8862b94)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6224b4df8862b94)]
    fn native_f6224b4df8862b94(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6224b4df8862b94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15a7e417f529e647(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15A7E417F529E647,
        GROUP_NAME,
        "count_pcre_s_a_za_z_15a7e417f529e647"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15a7e417f529e647)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15a7e417f529e647)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15a7e417f529e647)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15a7e417f529e647)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15a7e417f529e647)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15a7e417f529e647)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15a7e417f529e647)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15a7e417f529e647)]
    #[bench::space_run(args = (8usize), setup = setup_native_15a7e417f529e647)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15a7e417f529e647)]
    #[bench::alternating(args = (10usize), setup = setup_native_15a7e417f529e647)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15a7e417f529e647)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15a7e417f529e647)]
    fn native_15a7e417f529e647(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15a7e417f529e647"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c83d3e95e4d253fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C83D3E95E4D253FC,
        GROUP_NAME,
        "count_pcre_w_0_2_w_c83d3e95e4d253fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c83d3e95e4d253fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c83d3e95e4d253fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c83d3e95e4d253fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c83d3e95e4d253fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c83d3e95e4d253fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c83d3e95e4d253fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c83d3e95e4d253fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c83d3e95e4d253fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_c83d3e95e4d253fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c83d3e95e4d253fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_c83d3e95e4d253fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c83d3e95e4d253fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c83d3e95e4d253fc)]
    fn native_c83d3e95e4d253fc(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c83d3e95e4d253fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa1b5c2092aa1e39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA1B5C2092AA1E39,
        GROUP_NAME,
        "count_pcre_p_d_d_y_aa1b5c2092aa1e39"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa1b5c2092aa1e39)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa1b5c2092aa1e39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa1b5c2092aa1e39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa1b5c2092aa1e39)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa1b5c2092aa1e39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa1b5c2092aa1e39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa1b5c2092aa1e39)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa1b5c2092aa1e39)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa1b5c2092aa1e39)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa1b5c2092aa1e39)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa1b5c2092aa1e39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa1b5c2092aa1e39)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa1b5c2092aa1e39)]
    fn native_aa1b5c2092aa1e39(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa1b5c2092aa1e39"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5869a5789f241019(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5869A5789F241019, GROUP_NAME, "count_pcre_s_5869a5789f241019")]
    #[bench::empty(args = (0usize), setup = setup_native_5869a5789f241019)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5869a5789f241019)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5869a5789f241019)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5869a5789f241019)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5869a5789f241019)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5869a5789f241019)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5869a5789f241019)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5869a5789f241019)]
    #[bench::space_run(args = (8usize), setup = setup_native_5869a5789f241019)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5869a5789f241019)]
    #[bench::alternating(args = (10usize), setup = setup_native_5869a5789f241019)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5869a5789f241019)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5869a5789f241019)]
    fn native_5869a5789f241019(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5869a5789f241019"
        );
        std::hint::black_box(result)
    }
    fn setup_native_551ab4e14ee0febc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_551AB4E14EE0FEBC,
        GROUP_NAME,
        "count_pcre_https_github_archive_a_551ab4e14ee0febc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_551ab4e14ee0febc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_551ab4e14ee0febc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_551ab4e14ee0febc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_551ab4e14ee0febc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_551ab4e14ee0febc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_551ab4e14ee0febc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_551ab4e14ee0febc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_551ab4e14ee0febc)]
    #[bench::space_run(args = (8usize), setup = setup_native_551ab4e14ee0febc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_551ab4e14ee0febc)]
    #[bench::alternating(args = (10usize), setup = setup_native_551ab4e14ee0febc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_551ab4e14ee0febc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_551ab4e14ee0febc)]
    fn native_551ab4e14ee0febc(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_551ab4e14ee0febc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32d763ba7fcc5a90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32D763BA7FCC5A90,
        GROUP_NAME,
        "count_pcre_url_data_image_32d763ba7fcc5a90"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32d763ba7fcc5a90)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32d763ba7fcc5a90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32d763ba7fcc5a90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32d763ba7fcc5a90)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32d763ba7fcc5a90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32d763ba7fcc5a90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32d763ba7fcc5a90)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32d763ba7fcc5a90)]
    #[bench::space_run(args = (8usize), setup = setup_native_32d763ba7fcc5a90)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32d763ba7fcc5a90)]
    #[bench::alternating(args = (10usize), setup = setup_native_32d763ba7fcc5a90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32d763ba7fcc5a90)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32d763ba7fcc5a90)]
    fn native_32d763ba7fcc5a90(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32d763ba7fcc5a90"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4785f0986ea7ea57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4785F0986EA7EA57,
        GROUP_NAME,
        "count_pcre_url_s_a_z_4785f0986ea7ea57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4785f0986ea7ea57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4785f0986ea7ea57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4785f0986ea7ea57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4785f0986ea7ea57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4785f0986ea7ea57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4785f0986ea7ea57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4785f0986ea7ea57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4785f0986ea7ea57)]
    #[bench::space_run(args = (8usize), setup = setup_native_4785f0986ea7ea57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4785f0986ea7ea57)]
    #[bench::alternating(args = (10usize), setup = setup_native_4785f0986ea7ea57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4785f0986ea7ea57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4785f0986ea7ea57)]
    fn native_4785f0986ea7ea57(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4785f0986ea7ea57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_83da743b0bb228cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_83DA743B0BB228CC,
        GROUP_NAME,
        "count_pcre_url_s_a_z_83da743b0bb228cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_83da743b0bb228cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_83da743b0bb228cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_83da743b0bb228cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_83da743b0bb228cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_83da743b0bb228cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_83da743b0bb228cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_83da743b0bb228cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_83da743b0bb228cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_83da743b0bb228cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_83da743b0bb228cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_83da743b0bb228cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_83da743b0bb228cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_83da743b0bb228cc)]
    fn native_83da743b0bb228cc(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_83da743b0bb228cc"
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
                criterion::BenchmarkId::new(NATIVE_FAB192EE19ACBE19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fab192ee19acbe19(regime);
                    bencher.iter(|| native_fab192ee19acbe19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EEACB27153517112.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eeacb27153517112(regime);
                    bencher.iter(|| native_eeacb27153517112(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44CBF20F229385DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44cbf20f229385da(regime);
                    bencher.iter(|| native_44cbf20f229385da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B01E1F7DBCDC8D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b01e1f7dbcdc8d3(regime);
                    bencher.iter(|| native_4b01e1f7dbcdc8d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A4E67F9EBA83D8C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a4e67f9eba83d8c7(regime);
                    bencher.iter(|| native_a4e67f9eba83d8c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_61FF327C37C76D04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_61ff327c37c76d04(regime);
                    bencher.iter(|| native_61ff327c37c76d04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9CEE53722C278430.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9cee53722c278430(regime);
                    bencher.iter(|| native_9cee53722c278430(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BFDDCF11EC54C5E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bfddcf11ec54c5e1(regime);
                    bencher.iter(|| native_bfddcf11ec54c5e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A0EA40A637561EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a0ea40a637561ee(regime);
                    bencher.iter(|| native_5a0ea40a637561ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C6AAF4E911EAC9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c6aaf4e911eac9f(regime);
                    bencher.iter(|| native_8c6aaf4e911eac9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6DD7B93ECA2AD08D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6dd7b93eca2ad08d(regime);
                    bencher.iter(|| native_6dd7b93eca2ad08d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D0156D919A9D0B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d0156d919a9d0b7(regime);
                    bencher.iter(|| native_2d0156d919a9d0b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6224B4DF8862B94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6224b4df8862b94(regime);
                    bencher.iter(|| native_f6224b4df8862b94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15A7E417F529E647.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15a7e417f529e647(regime);
                    bencher.iter(|| native_15a7e417f529e647(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C83D3E95E4D253FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c83d3e95e4d253fc(regime);
                    bencher.iter(|| native_c83d3e95e4d253fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA1B5C2092AA1E39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa1b5c2092aa1e39(regime);
                    bencher.iter(|| native_aa1b5c2092aa1e39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5869A5789F241019.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5869a5789f241019(regime);
                    bencher.iter(|| native_5869a5789f241019(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_551AB4E14EE0FEBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_551ab4e14ee0febc(regime);
                    bencher.iter(|| native_551ab4e14ee0febc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32D763BA7FCC5A90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32d763ba7fcc5a90(regime);
                    bencher.iter(|| native_32d763ba7fcc5a90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4785F0986EA7EA57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4785f0986ea7ea57(regime);
                    bencher.iter(|| native_4785f0986ea7ea57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_83DA743B0BB228CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_83da743b0bb228cc(regime);
                    bencher.iter(|| native_83da743b0bb228cc(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_FAB192EE19ACBE19 , NATIVE_EEACB27153517112 , NATIVE_44CBF20F229385DA , NATIVE_4B01E1F7DBCDC8D3 , NATIVE_A4E67F9EBA83D8C7 , NATIVE_61FF327C37C76D04 , NATIVE_9CEE53722C278430 , NATIVE_BFDDCF11EC54C5E1 , NATIVE_5A0EA40A637561EE , NATIVE_8C6AAF4E911EAC9F , NATIVE_6DD7B93ECA2AD08D , NATIVE_2D0156D919A9D0B7 , NATIVE_F6224B4DF8862B94 , NATIVE_15A7E417F529E647 , NATIVE_C83D3E95E4D253FC , NATIVE_AA1B5C2092AA1E39 , NATIVE_5869A5789F241019 , NATIVE_551AB4E14EE0FEBC , NATIVE_32D763BA7FCC5A90 , NATIVE_4785F0986EA7EA57 , NATIVE_83DA743B0BB228CC] , } , } ,);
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
