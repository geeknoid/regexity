//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_anchored_002";
regexity::regex!(Native0, "^(unix|ldapi)://", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(unix|ldapi)://", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^(Remove-entry|Removed) ", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^(Remove-entry|Removed) ", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\A(action|active)_", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\A(action|active)_", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^(From|Reply-To): ", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(From|Reply-To): ", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\A(home|linux)brew-", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\A(home|linux)brew-", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(text|image)\\/", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(text|image)\\/", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(ht|f)tps?://", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(ht|f)tps?://", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(#|/|https?://|(mailto|tel|sms):)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(#|/|https?://|(mailto|tel|sms):)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(#|//|https?://|(mailto|tel|sms):)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(#|//|https?://|(mailto|tel|sms):)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(AND |OR |)(((NOT |))I?LIKE)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(AND |OR |)(((NOT |))I?LIKE)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^(http|ftp|/)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^(http|ftp|/)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^(select|show|set)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(select|show|set)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^(javascript|vbscript|data:)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(javascript|vbscript|data:)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(if|else|elsif)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(if|else|elsif)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(javascript:|mailto:|#)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(javascript:|mailto:|#)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(otool|install_name_tool|lipo)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(otool|install_name_tool|lipo)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(javascript:|vbscript:|data:)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(javascript:|vbscript:|data:)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^(bPod|Pocket Casts|Player FM)$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(bPod|Pocket Casts|Player FM)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(all|sub|base)$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(all|sub|base)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(feimage|image|use)$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(feimage|image|use)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(if|elsif|else)$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(if|elsif|else)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(http|ftp|file)s?://", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(http|ftp|file)s?://", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(?<operation>add|update|delete)-(?<type>state|transition)$",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(?<operation>add|update|delete)-(?<type>state|transition)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(Test ID|Message|References):", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(Test ID|Message|References):", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\A(?<size>tiny|medium|long)(?:text|blob)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\A(?<size>tiny|medium|long)(?:text|blob)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(email|phone|address|website)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(email|phone|address|website)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^(ENUM|SET|VARCHAR|VARBINARY)$", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^(ENUM|SET|VARCHAR|VARBINARY)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(ANALYZE|EXPLAIN|SELECT|SHOW)[[:space:]]+",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^(ANALYZE|EXPLAIN|SELECT|SHOW)[[:space:]]+",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(cvs|bzr|hg|fossil)://", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(cvs|bzr|hg|fossil)://", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^(now|today|yesterday|yesterdaySameTime|last[ -]?(?:week|month|year))$",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^(now|today|yesterday|yesterdaySameTime|last[ -]?(?:week|month|year))$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^(http:\\/\\/|https:\\/\\/|www\\.|ftp|php:\\/\\/)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^(http:\\/\\/|https:\\/\\/|www\\.|ftp|php:\\/\\/)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(h|p|u|dt|e)-", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(h|p|u|dt|e)-", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10277usize,
        id: "278d732631c8786c",
        pattern: "^(unix|ldapi)://",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 9589usize,
        id: "28d4e13e9dcc038b",
        pattern: "^(Remove-entry|Removed) ",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsimport.perl",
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
        index: 7045usize,
        id: "53b1d6ce7de01c36",
        pattern: "\\A(action|active)_",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/guides/rails_guides/markdown/renderer.rb",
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
        index: 9557usize,
        id: "b3559079d8f86f90",
        pattern: "^(From|Reply-To): ",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-mail.php",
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
        index: 7049usize,
        id: "b7cef33b1edffd81",
        pattern: "\\A(home|linux)brew-",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/tap_constants.rb",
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
        index: 10268usize,
        id: "d7f0c5af78d4a7bd",
        pattern: "^(text|image)\\/",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Attachment.pm",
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
        index: 10197usize,
        id: "a36b465975ec3aee",
        pattern: "^(ht|f)tps?://",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/ID3/getid3.php",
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
        index: 8747usize,
        id: "18fe1d6c132f7951",
        pattern: "^(#|/|https?://|(mailto|tel|sms):)",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/models/PageLookupItem.php",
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
        index: 8746usize,
        id: "4ea65562a4afafb4",
        pattern: "^(#|//|https?://|(mailto|tel|sms):)",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Routing/UrlGenerator.php",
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
        index: 9529usize,
        id: "cfefb017476a604f",
        pattern: "^(AND |OR |)(((NOT |))I?LIKE)",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/conditions/LikeConditionBuilder.php",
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
        index: 10187usize,
        id: "36cd1003ba4aebbf",
        pattern: "^(http|ftp|/)",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/provider/package/freebsd/pkgng.rb",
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
        index: 10254usize,
        id: "430a0dbd2d02196b",
        pattern: "^(select|show|set)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_db.php",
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
        index: 10214usize,
        id: "5d4bd472175467fc",
        pattern: "^(javascript|vbscript|data:)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 10201usize,
        id: "68804780f8f62a1b",
        pattern: "^(if|else|elsif)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve_script.php",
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
        index: 10212usize,
        id: "6a0c1479de4f8422",
        pattern: "^(javascript:|mailto:|#)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_html2text.php",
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
        index: 10240usize,
        id: "9c4a45469237c3b1",
        pattern: "^(otool|install_name_tool|lipo)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
        index: 10213usize,
        id: "da6732a9c91dca62",
        pattern: "^(javascript:|vbscript:|data:)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/UrlHelper.php",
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
        index: 10115usize,
        id: "21bb1acaa89644c7",
        pattern: "^(bPod|Pocket Casts|Player FM)$",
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
        index: 10097usize,
        id: "2a867af537bc9be8",
        pattern: "^(all|sub|base)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/index.php",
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
        index: 10139usize,
        id: "2fe4812c362e1a40",
        pattern: "^(feimage|image|use)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 10202usize,
        id: "59db5b605b8ea427",
        pattern: "^(if|elsif|else)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve.php",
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
        index: 10188usize,
        id: "ceda90a48a765942",
        pattern: "^(http|ftp|file)s?://",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_string_replacer.php",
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
        index: 9366usize,
        id: "8514677c436475f8",
        pattern: "^(?<operation>add|update|delete)-(?<type>state|transition)$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/workflows/src/WorkflowStateTransitionOperationsAccessCheck.php",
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
        index: 9605usize,
        id: "f002789fa994ef44",
        pattern: "^(Test ID|Message|References):",
        engine: "Perl Regexp",
        url: "https://github.com/sullo/nikto/blob/312645d873478a77986627ab1fc8cffe595e85d4/program/utils/replay.pl",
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
        index: 7019usize,
        id: "1be0d90c2080490e",
        pattern: "\\A(?<size>tiny|medium|long)(?:text|blob)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/mysql/schema_dumper.rb",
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
        index: 10133usize,
        id: "9060eb649592aebf",
        pattern: "^(email|phone|address|website)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_vcard.php",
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
        index: 9546usize,
        id: "a4537b91d9a95ec6",
        pattern: "^(ENUM|SET|VARCHAR|VARBINARY)$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Database/Routines.php",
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
        index: 9528usize,
        id: "57468c83328d94cd",
        pattern: "^(ANALYZE|EXPLAIN|SELECT|SHOW)[[:space:]]+",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Html/Generator.php",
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
        index: 10126usize,
        id: "f68be255d6d2dff7",
        pattern: "^(cvs|bzr|hg|fossil)://",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 10236usize,
        id: "4ff327c7944c7dd5",
        pattern: "^(now|today|yesterday|yesterdaySameTime|last[ -]?(?:week|month|year))$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Period/Factory.php",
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
        index: 10160usize,
        id: "be44320620669582",
        pattern: "^(http:\\/\\/|https:\\/\\/|www\\.|ftp|php:\\/\\/)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/helpers/path_helper.php",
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
        index: 10198usize,
        id: "18e5712c6371631b",
        pattern: "^(h|p|u|dt|e)-",
        engine: "Ruby Onigmo",
        url: "https://github.com/mastodon/mastodon/blob/d79f2c5a709e6cff12ed65452fa1526dacb1dacd/lib/sanitize_ext/sanitize_config.rb",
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
    fn setup_rust_278d732631c8786c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_278D732631C8786C,
        GROUP_NAME,
        "count_rust_unix_ldapi_278d732631c8786c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_278d732631c8786c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_278d732631c8786c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_278d732631c8786c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_278d732631c8786c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_278d732631c8786c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_278d732631c8786c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_278d732631c8786c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_278d732631c8786c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_278d732631c8786c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_278d732631c8786c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_278d732631c8786c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_278d732631c8786c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_278d732631c8786c)]
    fn rust_278d732631c8786c(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_278d732631c8786c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_278d732631c8786c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_278D732631C8786C,
        GROUP_NAME,
        "count_rust_unix_ldapi_278d732631c8786c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_278d732631c8786c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_278d732631c8786c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_278d732631c8786c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_278d732631c8786c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_278d732631c8786c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_278d732631c8786c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_278d732631c8786c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_278d732631c8786c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_278d732631c8786c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_278d732631c8786c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_278d732631c8786c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_278d732631c8786c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_278d732631c8786c)]
    fn reference_278d732631c8786c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_278d732631c8786c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28d4e13e9dcc038b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28D4E13E9DCC038B,
        GROUP_NAME,
        "count_pcre_remove_entry_removed_28d4e13e9dcc038b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28d4e13e9dcc038b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28d4e13e9dcc038b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28d4e13e9dcc038b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28d4e13e9dcc038b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28d4e13e9dcc038b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28d4e13e9dcc038b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28d4e13e9dcc038b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28d4e13e9dcc038b)]
    #[bench::space_run(args = (8usize), setup = setup_native_28d4e13e9dcc038b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28d4e13e9dcc038b)]
    #[bench::alternating(args = (10usize), setup = setup_native_28d4e13e9dcc038b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28d4e13e9dcc038b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28d4e13e9dcc038b)]
    fn native_28d4e13e9dcc038b(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28d4e13e9dcc038b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28d4e13e9dcc038b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28D4E13E9DCC038B,
        GROUP_NAME,
        "count_rust_remove_entry_removed_28d4e13e9dcc038b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28d4e13e9dcc038b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28d4e13e9dcc038b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28d4e13e9dcc038b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28d4e13e9dcc038b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28d4e13e9dcc038b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28d4e13e9dcc038b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28d4e13e9dcc038b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28d4e13e9dcc038b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28d4e13e9dcc038b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28d4e13e9dcc038b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28d4e13e9dcc038b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28d4e13e9dcc038b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28d4e13e9dcc038b)]
    fn rust_28d4e13e9dcc038b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28d4e13e9dcc038b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28d4e13e9dcc038b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28D4E13E9DCC038B,
        GROUP_NAME,
        "count_rust_remove_entry_removed_28d4e13e9dcc038b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28d4e13e9dcc038b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28d4e13e9dcc038b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28d4e13e9dcc038b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28d4e13e9dcc038b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28d4e13e9dcc038b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28d4e13e9dcc038b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28d4e13e9dcc038b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28d4e13e9dcc038b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28d4e13e9dcc038b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28d4e13e9dcc038b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28d4e13e9dcc038b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28d4e13e9dcc038b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28d4e13e9dcc038b)]
    fn reference_28d4e13e9dcc038b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28d4e13e9dcc038b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53b1d6ce7de01c36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53B1D6CE7DE01C36,
        GROUP_NAME,
        "count_pcre_a_action_active_53b1d6ce7de01c36"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53b1d6ce7de01c36)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53b1d6ce7de01c36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53b1d6ce7de01c36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53b1d6ce7de01c36)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53b1d6ce7de01c36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53b1d6ce7de01c36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53b1d6ce7de01c36)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53b1d6ce7de01c36)]
    #[bench::space_run(args = (8usize), setup = setup_native_53b1d6ce7de01c36)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53b1d6ce7de01c36)]
    #[bench::alternating(args = (10usize), setup = setup_native_53b1d6ce7de01c36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53b1d6ce7de01c36)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53b1d6ce7de01c36)]
    fn native_53b1d6ce7de01c36(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53b1d6ce7de01c36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53b1d6ce7de01c36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53B1D6CE7DE01C36,
        GROUP_NAME,
        "count_rust_a_action_active_53b1d6ce7de01c36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53b1d6ce7de01c36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53b1d6ce7de01c36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53b1d6ce7de01c36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53b1d6ce7de01c36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53b1d6ce7de01c36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53b1d6ce7de01c36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53b1d6ce7de01c36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53b1d6ce7de01c36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53b1d6ce7de01c36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53b1d6ce7de01c36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53b1d6ce7de01c36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53b1d6ce7de01c36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53b1d6ce7de01c36)]
    fn rust_53b1d6ce7de01c36(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53b1d6ce7de01c36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53b1d6ce7de01c36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53B1D6CE7DE01C36,
        GROUP_NAME,
        "count_rust_a_action_active_53b1d6ce7de01c36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53b1d6ce7de01c36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53b1d6ce7de01c36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53b1d6ce7de01c36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53b1d6ce7de01c36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53b1d6ce7de01c36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53b1d6ce7de01c36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53b1d6ce7de01c36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53b1d6ce7de01c36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53b1d6ce7de01c36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53b1d6ce7de01c36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53b1d6ce7de01c36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53b1d6ce7de01c36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53b1d6ce7de01c36)]
    fn reference_53b1d6ce7de01c36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53b1d6ce7de01c36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3559079d8f86f90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3559079D8F86F90,
        GROUP_NAME,
        "count_rust_from_reply_to_b3559079d8f86f90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3559079d8f86f90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3559079d8f86f90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3559079d8f86f90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3559079d8f86f90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3559079d8f86f90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3559079d8f86f90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3559079d8f86f90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3559079d8f86f90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3559079d8f86f90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3559079d8f86f90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3559079d8f86f90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3559079d8f86f90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3559079d8f86f90)]
    fn rust_b3559079d8f86f90(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3559079d8f86f90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3559079d8f86f90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3559079D8F86F90,
        GROUP_NAME,
        "count_rust_from_reply_to_b3559079d8f86f90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3559079d8f86f90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3559079d8f86f90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3559079d8f86f90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3559079d8f86f90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3559079d8f86f90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3559079d8f86f90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3559079d8f86f90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3559079d8f86f90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3559079d8f86f90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3559079d8f86f90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3559079d8f86f90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3559079d8f86f90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3559079d8f86f90)]
    fn reference_b3559079d8f86f90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3559079d8f86f90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7cef33b1edffd81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7CEF33B1EDFFD81,
        GROUP_NAME,
        "count_rust_a_home_linux_brew_b7cef33b1edffd81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7cef33b1edffd81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7cef33b1edffd81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7cef33b1edffd81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7cef33b1edffd81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7cef33b1edffd81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7cef33b1edffd81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7cef33b1edffd81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7cef33b1edffd81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7cef33b1edffd81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7cef33b1edffd81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7cef33b1edffd81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7cef33b1edffd81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7cef33b1edffd81)]
    fn rust_b7cef33b1edffd81(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7cef33b1edffd81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7cef33b1edffd81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7CEF33B1EDFFD81,
        GROUP_NAME,
        "count_rust_a_home_linux_brew_b7cef33b1edffd81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7cef33b1edffd81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7cef33b1edffd81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7cef33b1edffd81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7cef33b1edffd81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7cef33b1edffd81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7cef33b1edffd81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7cef33b1edffd81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7cef33b1edffd81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7cef33b1edffd81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7cef33b1edffd81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7cef33b1edffd81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7cef33b1edffd81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7cef33b1edffd81)]
    fn reference_b7cef33b1edffd81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7cef33b1edffd81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7f0c5af78d4a7bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7F0C5AF78D4A7BD,
        GROUP_NAME,
        "count_rust_text_image_d7f0c5af78d4a7bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7f0c5af78d4a7bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7f0c5af78d4a7bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7f0c5af78d4a7bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7f0c5af78d4a7bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7f0c5af78d4a7bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7f0c5af78d4a7bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7f0c5af78d4a7bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7f0c5af78d4a7bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7f0c5af78d4a7bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7f0c5af78d4a7bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7f0c5af78d4a7bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7f0c5af78d4a7bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7f0c5af78d4a7bd)]
    fn rust_d7f0c5af78d4a7bd(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7f0c5af78d4a7bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7f0c5af78d4a7bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7F0C5AF78D4A7BD,
        GROUP_NAME,
        "count_rust_text_image_d7f0c5af78d4a7bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7f0c5af78d4a7bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7f0c5af78d4a7bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7f0c5af78d4a7bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7f0c5af78d4a7bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7f0c5af78d4a7bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7f0c5af78d4a7bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7f0c5af78d4a7bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7f0c5af78d4a7bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7f0c5af78d4a7bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7f0c5af78d4a7bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7f0c5af78d4a7bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7f0c5af78d4a7bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7f0c5af78d4a7bd)]
    fn reference_d7f0c5af78d4a7bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7f0c5af78d4a7bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a36b465975ec3aee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A36B465975EC3AEE,
        GROUP_NAME,
        "count_rust_ht_f_tps_a36b465975ec3aee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a36b465975ec3aee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a36b465975ec3aee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a36b465975ec3aee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a36b465975ec3aee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a36b465975ec3aee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a36b465975ec3aee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a36b465975ec3aee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a36b465975ec3aee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a36b465975ec3aee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a36b465975ec3aee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a36b465975ec3aee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a36b465975ec3aee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a36b465975ec3aee)]
    fn rust_a36b465975ec3aee(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a36b465975ec3aee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a36b465975ec3aee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A36B465975EC3AEE,
        GROUP_NAME,
        "count_rust_ht_f_tps_a36b465975ec3aee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a36b465975ec3aee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a36b465975ec3aee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a36b465975ec3aee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a36b465975ec3aee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a36b465975ec3aee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a36b465975ec3aee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a36b465975ec3aee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a36b465975ec3aee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a36b465975ec3aee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a36b465975ec3aee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a36b465975ec3aee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a36b465975ec3aee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a36b465975ec3aee)]
    fn reference_a36b465975ec3aee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a36b465975ec3aee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18fe1d6c132f7951(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18FE1D6C132F7951,
        GROUP_NAME,
        "count_pcre_https_mailto_tel_sms_18fe1d6c132f7951"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18fe1d6c132f7951)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18fe1d6c132f7951)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18fe1d6c132f7951)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18fe1d6c132f7951)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18fe1d6c132f7951)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18fe1d6c132f7951)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18fe1d6c132f7951)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18fe1d6c132f7951)]
    #[bench::space_run(args = (8usize), setup = setup_native_18fe1d6c132f7951)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18fe1d6c132f7951)]
    #[bench::alternating(args = (10usize), setup = setup_native_18fe1d6c132f7951)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18fe1d6c132f7951)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18fe1d6c132f7951)]
    fn native_18fe1d6c132f7951(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18fe1d6c132f7951"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18fe1d6c132f7951(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18FE1D6C132F7951,
        GROUP_NAME,
        "count_rust_https_mailto_tel_sms_18fe1d6c132f7951"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18fe1d6c132f7951)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18fe1d6c132f7951)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18fe1d6c132f7951)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18fe1d6c132f7951)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18fe1d6c132f7951)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18fe1d6c132f7951)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18fe1d6c132f7951)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18fe1d6c132f7951)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18fe1d6c132f7951)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18fe1d6c132f7951)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18fe1d6c132f7951)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18fe1d6c132f7951)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18fe1d6c132f7951)]
    fn rust_18fe1d6c132f7951(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18fe1d6c132f7951"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18fe1d6c132f7951(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18FE1D6C132F7951,
        GROUP_NAME,
        "count_rust_https_mailto_tel_sms_18fe1d6c132f7951"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18fe1d6c132f7951)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18fe1d6c132f7951)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18fe1d6c132f7951)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18fe1d6c132f7951)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18fe1d6c132f7951)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18fe1d6c132f7951)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18fe1d6c132f7951)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18fe1d6c132f7951)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18fe1d6c132f7951)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18fe1d6c132f7951)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18fe1d6c132f7951)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18fe1d6c132f7951)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18fe1d6c132f7951)]
    fn reference_18fe1d6c132f7951(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18fe1d6c132f7951"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ea65562a4afafb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4EA65562A4AFAFB4,
        GROUP_NAME,
        "count_pcre_https_mailto_tel_sms_4ea65562a4afafb4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ea65562a4afafb4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ea65562a4afafb4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ea65562a4afafb4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ea65562a4afafb4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ea65562a4afafb4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ea65562a4afafb4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ea65562a4afafb4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ea65562a4afafb4)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ea65562a4afafb4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ea65562a4afafb4)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ea65562a4afafb4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ea65562a4afafb4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ea65562a4afafb4)]
    fn native_4ea65562a4afafb4(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ea65562a4afafb4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ea65562a4afafb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4EA65562A4AFAFB4,
        GROUP_NAME,
        "count_rust_https_mailto_tel_sms_4ea65562a4afafb4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ea65562a4afafb4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ea65562a4afafb4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ea65562a4afafb4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ea65562a4afafb4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ea65562a4afafb4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ea65562a4afafb4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ea65562a4afafb4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ea65562a4afafb4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ea65562a4afafb4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ea65562a4afafb4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ea65562a4afafb4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ea65562a4afafb4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ea65562a4afafb4)]
    fn rust_4ea65562a4afafb4(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ea65562a4afafb4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ea65562a4afafb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4EA65562A4AFAFB4,
        GROUP_NAME,
        "count_rust_https_mailto_tel_sms_4ea65562a4afafb4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ea65562a4afafb4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ea65562a4afafb4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ea65562a4afafb4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ea65562a4afafb4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ea65562a4afafb4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ea65562a4afafb4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ea65562a4afafb4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ea65562a4afafb4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ea65562a4afafb4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ea65562a4afafb4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ea65562a4afafb4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ea65562a4afafb4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ea65562a4afafb4)]
    fn reference_4ea65562a4afafb4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ea65562a4afafb4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cfefb017476a604f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFEFB017476A604F,
        GROUP_NAME,
        "count_rust_and_or_not_i_cfefb017476a604f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cfefb017476a604f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cfefb017476a604f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cfefb017476a604f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cfefb017476a604f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cfefb017476a604f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cfefb017476a604f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cfefb017476a604f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cfefb017476a604f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cfefb017476a604f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cfefb017476a604f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cfefb017476a604f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cfefb017476a604f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cfefb017476a604f)]
    fn rust_cfefb017476a604f(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cfefb017476a604f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfefb017476a604f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFEFB017476A604F,
        GROUP_NAME,
        "count_rust_and_or_not_i_cfefb017476a604f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfefb017476a604f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfefb017476a604f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfefb017476a604f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfefb017476a604f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfefb017476a604f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfefb017476a604f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfefb017476a604f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfefb017476a604f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfefb017476a604f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfefb017476a604f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfefb017476a604f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfefb017476a604f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfefb017476a604f)]
    fn reference_cfefb017476a604f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfefb017476a604f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36cd1003ba4aebbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36CD1003BA4AEBBF,
        GROUP_NAME,
        "count_rust_http_ftp_36cd1003ba4aebbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36cd1003ba4aebbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36cd1003ba4aebbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36cd1003ba4aebbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36cd1003ba4aebbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36cd1003ba4aebbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36cd1003ba4aebbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36cd1003ba4aebbf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36cd1003ba4aebbf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36cd1003ba4aebbf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36cd1003ba4aebbf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36cd1003ba4aebbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36cd1003ba4aebbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36cd1003ba4aebbf)]
    fn rust_36cd1003ba4aebbf(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36cd1003ba4aebbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36cd1003ba4aebbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36CD1003BA4AEBBF,
        GROUP_NAME,
        "count_rust_http_ftp_36cd1003ba4aebbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36cd1003ba4aebbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36cd1003ba4aebbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36cd1003ba4aebbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36cd1003ba4aebbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36cd1003ba4aebbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36cd1003ba4aebbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36cd1003ba4aebbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36cd1003ba4aebbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36cd1003ba4aebbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36cd1003ba4aebbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36cd1003ba4aebbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36cd1003ba4aebbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36cd1003ba4aebbf)]
    fn reference_36cd1003ba4aebbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36cd1003ba4aebbf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_430a0dbd2d02196b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_430A0DBD2D02196B,
        GROUP_NAME,
        "count_pcre_select_show_set_430a0dbd2d02196b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_430a0dbd2d02196b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_430a0dbd2d02196b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_430a0dbd2d02196b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_430a0dbd2d02196b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_430a0dbd2d02196b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_430a0dbd2d02196b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_430a0dbd2d02196b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_430a0dbd2d02196b)]
    #[bench::space_run(args = (8usize), setup = setup_native_430a0dbd2d02196b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_430a0dbd2d02196b)]
    #[bench::alternating(args = (10usize), setup = setup_native_430a0dbd2d02196b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_430a0dbd2d02196b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_430a0dbd2d02196b)]
    fn native_430a0dbd2d02196b(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_430a0dbd2d02196b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_430a0dbd2d02196b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_430A0DBD2D02196B,
        GROUP_NAME,
        "count_rust_select_show_set_430a0dbd2d02196b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_430a0dbd2d02196b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_430a0dbd2d02196b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_430a0dbd2d02196b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_430a0dbd2d02196b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_430a0dbd2d02196b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_430a0dbd2d02196b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_430a0dbd2d02196b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_430a0dbd2d02196b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_430a0dbd2d02196b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_430a0dbd2d02196b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_430a0dbd2d02196b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_430a0dbd2d02196b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_430a0dbd2d02196b)]
    fn rust_430a0dbd2d02196b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_430a0dbd2d02196b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_430a0dbd2d02196b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_430A0DBD2D02196B,
        GROUP_NAME,
        "count_rust_select_show_set_430a0dbd2d02196b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_430a0dbd2d02196b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_430a0dbd2d02196b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_430a0dbd2d02196b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_430a0dbd2d02196b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_430a0dbd2d02196b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_430a0dbd2d02196b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_430a0dbd2d02196b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_430a0dbd2d02196b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_430a0dbd2d02196b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_430a0dbd2d02196b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_430a0dbd2d02196b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_430a0dbd2d02196b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_430a0dbd2d02196b)]
    fn reference_430a0dbd2d02196b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_430a0dbd2d02196b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d4bd472175467fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D4BD472175467FC,
        GROUP_NAME,
        "count_rust_javascript_vbscript_data_5d4bd472175467fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d4bd472175467fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d4bd472175467fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d4bd472175467fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d4bd472175467fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d4bd472175467fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d4bd472175467fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d4bd472175467fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d4bd472175467fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d4bd472175467fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d4bd472175467fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d4bd472175467fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d4bd472175467fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d4bd472175467fc)]
    fn rust_5d4bd472175467fc(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d4bd472175467fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d4bd472175467fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D4BD472175467FC,
        GROUP_NAME,
        "count_rust_javascript_vbscript_data_5d4bd472175467fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d4bd472175467fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d4bd472175467fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d4bd472175467fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d4bd472175467fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d4bd472175467fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d4bd472175467fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d4bd472175467fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d4bd472175467fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d4bd472175467fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d4bd472175467fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d4bd472175467fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d4bd472175467fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d4bd472175467fc)]
    fn reference_5d4bd472175467fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d4bd472175467fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68804780f8f62a1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68804780F8F62A1B,
        GROUP_NAME,
        "count_pcre_if_else_elsif_68804780f8f62a1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68804780f8f62a1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68804780f8f62a1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68804780f8f62a1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68804780f8f62a1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68804780f8f62a1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68804780f8f62a1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68804780f8f62a1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68804780f8f62a1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_68804780f8f62a1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68804780f8f62a1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_68804780f8f62a1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68804780f8f62a1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68804780f8f62a1b)]
    fn native_68804780f8f62a1b(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68804780f8f62a1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68804780f8f62a1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68804780F8F62A1B,
        GROUP_NAME,
        "count_rust_if_else_elsif_68804780f8f62a1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68804780f8f62a1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68804780f8f62a1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68804780f8f62a1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68804780f8f62a1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68804780f8f62a1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68804780f8f62a1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68804780f8f62a1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68804780f8f62a1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68804780f8f62a1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68804780f8f62a1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68804780f8f62a1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68804780f8f62a1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68804780f8f62a1b)]
    fn rust_68804780f8f62a1b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68804780f8f62a1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68804780f8f62a1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68804780F8F62A1B,
        GROUP_NAME,
        "count_rust_if_else_elsif_68804780f8f62a1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68804780f8f62a1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68804780f8f62a1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68804780f8f62a1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68804780f8f62a1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68804780f8f62a1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68804780f8f62a1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68804780f8f62a1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68804780f8f62a1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68804780f8f62a1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68804780f8f62a1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68804780f8f62a1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68804780f8f62a1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68804780f8f62a1b)]
    fn reference_68804780f8f62a1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68804780f8f62a1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a0c1479de4f8422(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A0C1479DE4F8422,
        GROUP_NAME,
        "count_rust_javascript_mailto_6a0c1479de4f8422"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a0c1479de4f8422)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a0c1479de4f8422)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a0c1479de4f8422)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a0c1479de4f8422)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a0c1479de4f8422)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a0c1479de4f8422)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a0c1479de4f8422)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a0c1479de4f8422)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a0c1479de4f8422)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a0c1479de4f8422)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a0c1479de4f8422)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a0c1479de4f8422)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a0c1479de4f8422)]
    fn rust_6a0c1479de4f8422(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a0c1479de4f8422"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a0c1479de4f8422(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A0C1479DE4F8422,
        GROUP_NAME,
        "count_rust_javascript_mailto_6a0c1479de4f8422"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a0c1479de4f8422)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a0c1479de4f8422)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a0c1479de4f8422)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a0c1479de4f8422)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a0c1479de4f8422)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a0c1479de4f8422)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a0c1479de4f8422)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a0c1479de4f8422)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a0c1479de4f8422)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a0c1479de4f8422)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a0c1479de4f8422)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a0c1479de4f8422)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a0c1479de4f8422)]
    fn reference_6a0c1479de4f8422(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a0c1479de4f8422"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c4a45469237c3b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C4A45469237C3B1,
        GROUP_NAME,
        "count_rust_otool_install_name_tool_9c4a45469237c3b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c4a45469237c3b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c4a45469237c3b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c4a45469237c3b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c4a45469237c3b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c4a45469237c3b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c4a45469237c3b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c4a45469237c3b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c4a45469237c3b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c4a45469237c3b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c4a45469237c3b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c4a45469237c3b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c4a45469237c3b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c4a45469237c3b1)]
    fn rust_9c4a45469237c3b1(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c4a45469237c3b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c4a45469237c3b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C4A45469237C3B1,
        GROUP_NAME,
        "count_rust_otool_install_name_tool_9c4a45469237c3b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c4a45469237c3b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c4a45469237c3b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c4a45469237c3b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c4a45469237c3b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c4a45469237c3b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c4a45469237c3b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c4a45469237c3b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c4a45469237c3b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c4a45469237c3b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c4a45469237c3b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c4a45469237c3b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c4a45469237c3b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c4a45469237c3b1)]
    fn reference_9c4a45469237c3b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c4a45469237c3b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da6732a9c91dca62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA6732A9C91DCA62,
        GROUP_NAME,
        "count_rust_javascript_vbscript_data_da6732a9c91dca62"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da6732a9c91dca62)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da6732a9c91dca62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da6732a9c91dca62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da6732a9c91dca62)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da6732a9c91dca62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da6732a9c91dca62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da6732a9c91dca62)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da6732a9c91dca62)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da6732a9c91dca62)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da6732a9c91dca62)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da6732a9c91dca62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da6732a9c91dca62)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da6732a9c91dca62)]
    fn rust_da6732a9c91dca62(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da6732a9c91dca62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da6732a9c91dca62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA6732A9C91DCA62,
        GROUP_NAME,
        "count_rust_javascript_vbscript_data_da6732a9c91dca62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da6732a9c91dca62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da6732a9c91dca62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da6732a9c91dca62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da6732a9c91dca62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da6732a9c91dca62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da6732a9c91dca62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da6732a9c91dca62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da6732a9c91dca62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da6732a9c91dca62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da6732a9c91dca62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da6732a9c91dca62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da6732a9c91dca62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da6732a9c91dca62)]
    fn reference_da6732a9c91dca62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da6732a9c91dca62"
        );
        std::hint::black_box(result)
    }
    fn setup_native_21bb1acaa89644c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_21BB1ACAA89644C7,
        GROUP_NAME,
        "count_pcre_bpod_pocket_casts_player_21bb1acaa89644c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_21bb1acaa89644c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_21bb1acaa89644c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_21bb1acaa89644c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_21bb1acaa89644c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_21bb1acaa89644c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_21bb1acaa89644c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_21bb1acaa89644c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_21bb1acaa89644c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_21bb1acaa89644c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_21bb1acaa89644c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_21bb1acaa89644c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_21bb1acaa89644c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_21bb1acaa89644c7)]
    fn native_21bb1acaa89644c7(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_21bb1acaa89644c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21bb1acaa89644c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21BB1ACAA89644C7,
        GROUP_NAME,
        "count_rust_bpod_pocket_casts_player_21bb1acaa89644c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21bb1acaa89644c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21bb1acaa89644c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21bb1acaa89644c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21bb1acaa89644c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21bb1acaa89644c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21bb1acaa89644c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21bb1acaa89644c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21bb1acaa89644c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21bb1acaa89644c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21bb1acaa89644c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21bb1acaa89644c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21bb1acaa89644c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21bb1acaa89644c7)]
    fn rust_21bb1acaa89644c7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21bb1acaa89644c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21bb1acaa89644c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21BB1ACAA89644C7,
        GROUP_NAME,
        "count_rust_bpod_pocket_casts_player_21bb1acaa89644c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21bb1acaa89644c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21bb1acaa89644c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21bb1acaa89644c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21bb1acaa89644c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21bb1acaa89644c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21bb1acaa89644c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21bb1acaa89644c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21bb1acaa89644c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21bb1acaa89644c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21bb1acaa89644c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21bb1acaa89644c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21bb1acaa89644c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21bb1acaa89644c7)]
    fn reference_21bb1acaa89644c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21bb1acaa89644c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a867af537bc9be8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A867AF537BC9BE8,
        GROUP_NAME,
        "count_pcre_all_sub_base_2a867af537bc9be8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a867af537bc9be8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a867af537bc9be8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a867af537bc9be8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a867af537bc9be8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a867af537bc9be8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a867af537bc9be8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a867af537bc9be8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a867af537bc9be8)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a867af537bc9be8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a867af537bc9be8)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a867af537bc9be8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a867af537bc9be8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a867af537bc9be8)]
    fn native_2a867af537bc9be8(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a867af537bc9be8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a867af537bc9be8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A867AF537BC9BE8,
        GROUP_NAME,
        "count_rust_all_sub_base_2a867af537bc9be8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a867af537bc9be8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a867af537bc9be8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a867af537bc9be8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a867af537bc9be8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a867af537bc9be8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a867af537bc9be8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a867af537bc9be8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a867af537bc9be8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a867af537bc9be8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a867af537bc9be8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a867af537bc9be8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a867af537bc9be8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a867af537bc9be8)]
    fn rust_2a867af537bc9be8(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a867af537bc9be8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a867af537bc9be8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A867AF537BC9BE8,
        GROUP_NAME,
        "count_rust_all_sub_base_2a867af537bc9be8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a867af537bc9be8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a867af537bc9be8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a867af537bc9be8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a867af537bc9be8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a867af537bc9be8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a867af537bc9be8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a867af537bc9be8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a867af537bc9be8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a867af537bc9be8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a867af537bc9be8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a867af537bc9be8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a867af537bc9be8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a867af537bc9be8)]
    fn reference_2a867af537bc9be8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a867af537bc9be8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2fe4812c362e1a40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2FE4812C362E1A40,
        GROUP_NAME,
        "count_pcre_feimage_image_use_2fe4812c362e1a40"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2fe4812c362e1a40)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2fe4812c362e1a40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2fe4812c362e1a40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2fe4812c362e1a40)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2fe4812c362e1a40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2fe4812c362e1a40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2fe4812c362e1a40)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2fe4812c362e1a40)]
    #[bench::space_run(args = (8usize), setup = setup_native_2fe4812c362e1a40)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2fe4812c362e1a40)]
    #[bench::alternating(args = (10usize), setup = setup_native_2fe4812c362e1a40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2fe4812c362e1a40)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2fe4812c362e1a40)]
    fn native_2fe4812c362e1a40(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2fe4812c362e1a40"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fe4812c362e1a40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FE4812C362E1A40,
        GROUP_NAME,
        "count_rust_feimage_image_use_2fe4812c362e1a40"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2fe4812c362e1a40)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fe4812c362e1a40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fe4812c362e1a40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fe4812c362e1a40)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fe4812c362e1a40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fe4812c362e1a40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fe4812c362e1a40)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fe4812c362e1a40)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fe4812c362e1a40)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fe4812c362e1a40)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fe4812c362e1a40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fe4812c362e1a40)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fe4812c362e1a40)]
    fn rust_2fe4812c362e1a40(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fe4812c362e1a40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fe4812c362e1a40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FE4812C362E1A40,
        GROUP_NAME,
        "count_rust_feimage_image_use_2fe4812c362e1a40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fe4812c362e1a40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fe4812c362e1a40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fe4812c362e1a40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fe4812c362e1a40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fe4812c362e1a40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fe4812c362e1a40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fe4812c362e1a40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fe4812c362e1a40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fe4812c362e1a40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fe4812c362e1a40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fe4812c362e1a40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fe4812c362e1a40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fe4812c362e1a40)]
    fn reference_2fe4812c362e1a40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fe4812c362e1a40"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59db5b605b8ea427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59DB5B605B8EA427,
        GROUP_NAME,
        "count_pcre_if_elsif_else_59db5b605b8ea427"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59db5b605b8ea427)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59db5b605b8ea427)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59db5b605b8ea427)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59db5b605b8ea427)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59db5b605b8ea427)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59db5b605b8ea427)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59db5b605b8ea427)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59db5b605b8ea427)]
    #[bench::space_run(args = (8usize), setup = setup_native_59db5b605b8ea427)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59db5b605b8ea427)]
    #[bench::alternating(args = (10usize), setup = setup_native_59db5b605b8ea427)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59db5b605b8ea427)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59db5b605b8ea427)]
    fn native_59db5b605b8ea427(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59db5b605b8ea427"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59db5b605b8ea427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59DB5B605B8EA427,
        GROUP_NAME,
        "count_rust_if_elsif_else_59db5b605b8ea427"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59db5b605b8ea427)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59db5b605b8ea427)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59db5b605b8ea427)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59db5b605b8ea427)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59db5b605b8ea427)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59db5b605b8ea427)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59db5b605b8ea427)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59db5b605b8ea427)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59db5b605b8ea427)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59db5b605b8ea427)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59db5b605b8ea427)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59db5b605b8ea427)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59db5b605b8ea427)]
    fn rust_59db5b605b8ea427(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59db5b605b8ea427"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59db5b605b8ea427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59DB5B605B8EA427,
        GROUP_NAME,
        "count_rust_if_elsif_else_59db5b605b8ea427"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59db5b605b8ea427)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59db5b605b8ea427)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59db5b605b8ea427)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59db5b605b8ea427)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59db5b605b8ea427)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59db5b605b8ea427)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59db5b605b8ea427)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59db5b605b8ea427)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59db5b605b8ea427)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59db5b605b8ea427)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59db5b605b8ea427)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59db5b605b8ea427)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59db5b605b8ea427)]
    fn reference_59db5b605b8ea427(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59db5b605b8ea427"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ceda90a48a765942(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CEDA90A48A765942,
        GROUP_NAME,
        "count_pcre_http_ftp_file_s_ceda90a48a765942"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ceda90a48a765942)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ceda90a48a765942)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ceda90a48a765942)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ceda90a48a765942)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ceda90a48a765942)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ceda90a48a765942)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ceda90a48a765942)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ceda90a48a765942)]
    #[bench::space_run(args = (8usize), setup = setup_native_ceda90a48a765942)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ceda90a48a765942)]
    #[bench::alternating(args = (10usize), setup = setup_native_ceda90a48a765942)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ceda90a48a765942)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ceda90a48a765942)]
    fn native_ceda90a48a765942(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ceda90a48a765942"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ceda90a48a765942(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEDA90A48A765942,
        GROUP_NAME,
        "count_rust_http_ftp_file_s_ceda90a48a765942"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ceda90a48a765942)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ceda90a48a765942)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ceda90a48a765942)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ceda90a48a765942)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ceda90a48a765942)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ceda90a48a765942)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ceda90a48a765942)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ceda90a48a765942)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ceda90a48a765942)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ceda90a48a765942)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ceda90a48a765942)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ceda90a48a765942)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ceda90a48a765942)]
    fn rust_ceda90a48a765942(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ceda90a48a765942"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ceda90a48a765942(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEDA90A48A765942,
        GROUP_NAME,
        "count_rust_http_ftp_file_s_ceda90a48a765942"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ceda90a48a765942)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ceda90a48a765942)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ceda90a48a765942)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ceda90a48a765942)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ceda90a48a765942)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ceda90a48a765942)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ceda90a48a765942)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ceda90a48a765942)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ceda90a48a765942)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ceda90a48a765942)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ceda90a48a765942)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ceda90a48a765942)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ceda90a48a765942)]
    fn reference_ceda90a48a765942(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ceda90a48a765942"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8514677c436475f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8514677C436475F8,
        GROUP_NAME,
        "count_pcre_operation_add_update_delete_8514677c436475f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8514677c436475f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8514677c436475f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8514677c436475f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8514677c436475f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8514677c436475f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8514677c436475f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8514677c436475f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8514677c436475f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_8514677c436475f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8514677c436475f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_8514677c436475f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8514677c436475f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8514677c436475f8)]
    fn native_8514677c436475f8(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8514677c436475f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8514677c436475f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8514677C436475F8,
        GROUP_NAME,
        "count_rust_operation_add_update_delete_8514677c436475f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8514677c436475f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8514677c436475f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8514677c436475f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8514677c436475f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8514677c436475f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8514677c436475f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8514677c436475f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8514677c436475f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8514677c436475f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8514677c436475f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8514677c436475f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8514677c436475f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8514677c436475f8)]
    fn rust_8514677c436475f8(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8514677c436475f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8514677c436475f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8514677C436475F8,
        GROUP_NAME,
        "count_rust_operation_add_update_delete_8514677c436475f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8514677c436475f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8514677c436475f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8514677c436475f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8514677c436475f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8514677c436475f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8514677c436475f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8514677c436475f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8514677c436475f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8514677c436475f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8514677c436475f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8514677c436475f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8514677c436475f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8514677c436475f8)]
    fn reference_8514677c436475f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8514677c436475f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f002789fa994ef44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F002789FA994EF44,
        GROUP_NAME,
        "count_rust_test_id_message_references_f002789fa994ef44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f002789fa994ef44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f002789fa994ef44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f002789fa994ef44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f002789fa994ef44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f002789fa994ef44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f002789fa994ef44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f002789fa994ef44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f002789fa994ef44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f002789fa994ef44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f002789fa994ef44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f002789fa994ef44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f002789fa994ef44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f002789fa994ef44)]
    fn rust_f002789fa994ef44(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f002789fa994ef44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f002789fa994ef44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F002789FA994EF44,
        GROUP_NAME,
        "count_rust_test_id_message_references_f002789fa994ef44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f002789fa994ef44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f002789fa994ef44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f002789fa994ef44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f002789fa994ef44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f002789fa994ef44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f002789fa994ef44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f002789fa994ef44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f002789fa994ef44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f002789fa994ef44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f002789fa994ef44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f002789fa994ef44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f002789fa994ef44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f002789fa994ef44)]
    fn reference_f002789fa994ef44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f002789fa994ef44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1be0d90c2080490e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1BE0D90C2080490E,
        GROUP_NAME,
        "count_rust_a_size_tiny_medium_1be0d90c2080490e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1be0d90c2080490e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1be0d90c2080490e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1be0d90c2080490e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1be0d90c2080490e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1be0d90c2080490e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1be0d90c2080490e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1be0d90c2080490e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1be0d90c2080490e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1be0d90c2080490e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1be0d90c2080490e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1be0d90c2080490e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1be0d90c2080490e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1be0d90c2080490e)]
    fn rust_1be0d90c2080490e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1be0d90c2080490e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1be0d90c2080490e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BE0D90C2080490E,
        GROUP_NAME,
        "count_rust_a_size_tiny_medium_1be0d90c2080490e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1be0d90c2080490e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1be0d90c2080490e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1be0d90c2080490e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1be0d90c2080490e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1be0d90c2080490e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1be0d90c2080490e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1be0d90c2080490e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1be0d90c2080490e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1be0d90c2080490e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1be0d90c2080490e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1be0d90c2080490e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1be0d90c2080490e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1be0d90c2080490e)]
    fn reference_1be0d90c2080490e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1be0d90c2080490e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9060eb649592aebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9060EB649592AEBF,
        GROUP_NAME,
        "count_rust_email_phone_address_website_9060eb649592aebf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9060eb649592aebf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9060eb649592aebf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9060eb649592aebf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9060eb649592aebf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9060eb649592aebf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9060eb649592aebf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9060eb649592aebf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9060eb649592aebf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9060eb649592aebf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9060eb649592aebf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9060eb649592aebf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9060eb649592aebf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9060eb649592aebf)]
    fn rust_9060eb649592aebf(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9060eb649592aebf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9060eb649592aebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9060EB649592AEBF,
        GROUP_NAME,
        "count_rust_email_phone_address_website_9060eb649592aebf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9060eb649592aebf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9060eb649592aebf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9060eb649592aebf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9060eb649592aebf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9060eb649592aebf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9060eb649592aebf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9060eb649592aebf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9060eb649592aebf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9060eb649592aebf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9060eb649592aebf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9060eb649592aebf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9060eb649592aebf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9060eb649592aebf)]
    fn reference_9060eb649592aebf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9060eb649592aebf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a4537b91d9a95ec6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A4537B91D9A95EC6,
        GROUP_NAME,
        "count_pcre_enum_set_varchar_varbinary_a4537b91d9a95ec6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a4537b91d9a95ec6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a4537b91d9a95ec6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a4537b91d9a95ec6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a4537b91d9a95ec6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a4537b91d9a95ec6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a4537b91d9a95ec6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a4537b91d9a95ec6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a4537b91d9a95ec6)]
    #[bench::space_run(args = (8usize), setup = setup_native_a4537b91d9a95ec6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a4537b91d9a95ec6)]
    #[bench::alternating(args = (10usize), setup = setup_native_a4537b91d9a95ec6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a4537b91d9a95ec6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a4537b91d9a95ec6)]
    fn native_a4537b91d9a95ec6(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a4537b91d9a95ec6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4537b91d9a95ec6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4537B91D9A95EC6,
        GROUP_NAME,
        "count_rust_enum_set_varchar_varbinary_a4537b91d9a95ec6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4537b91d9a95ec6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4537b91d9a95ec6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4537b91d9a95ec6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4537b91d9a95ec6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4537b91d9a95ec6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4537b91d9a95ec6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4537b91d9a95ec6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4537b91d9a95ec6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4537b91d9a95ec6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4537b91d9a95ec6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4537b91d9a95ec6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4537b91d9a95ec6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4537b91d9a95ec6)]
    fn rust_a4537b91d9a95ec6(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4537b91d9a95ec6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4537b91d9a95ec6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4537B91D9A95EC6,
        GROUP_NAME,
        "count_rust_enum_set_varchar_varbinary_a4537b91d9a95ec6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4537b91d9a95ec6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4537b91d9a95ec6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4537b91d9a95ec6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4537b91d9a95ec6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4537b91d9a95ec6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4537b91d9a95ec6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4537b91d9a95ec6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4537b91d9a95ec6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4537b91d9a95ec6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4537b91d9a95ec6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4537b91d9a95ec6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4537b91d9a95ec6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4537b91d9a95ec6)]
    fn reference_a4537b91d9a95ec6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4537b91d9a95ec6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57468c83328d94cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57468C83328D94CD,
        GROUP_NAME,
        "count_pcre_analyze_explain_select_show_57468c83328d94cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57468c83328d94cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57468c83328d94cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57468c83328d94cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57468c83328d94cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57468c83328d94cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57468c83328d94cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57468c83328d94cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57468c83328d94cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_57468c83328d94cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57468c83328d94cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_57468c83328d94cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57468c83328d94cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57468c83328d94cd)]
    fn native_57468c83328d94cd(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57468c83328d94cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57468c83328d94cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57468C83328D94CD,
        GROUP_NAME,
        "count_rust_analyze_explain_select_show_57468c83328d94cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57468c83328d94cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57468c83328d94cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57468c83328d94cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57468c83328d94cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57468c83328d94cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57468c83328d94cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57468c83328d94cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57468c83328d94cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57468c83328d94cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57468c83328d94cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57468c83328d94cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57468c83328d94cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57468c83328d94cd)]
    fn rust_57468c83328d94cd(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57468c83328d94cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57468c83328d94cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57468C83328D94CD,
        GROUP_NAME,
        "count_rust_analyze_explain_select_show_57468c83328d94cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57468c83328d94cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57468c83328d94cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57468c83328d94cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57468c83328d94cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57468c83328d94cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57468c83328d94cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57468c83328d94cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57468c83328d94cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57468c83328d94cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57468c83328d94cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57468c83328d94cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57468c83328d94cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57468c83328d94cd)]
    fn reference_57468c83328d94cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57468c83328d94cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f68be255d6d2dff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F68BE255D6D2DFF7,
        GROUP_NAME,
        "count_rust_cvs_bzr_hg_fossil_f68be255d6d2dff7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f68be255d6d2dff7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f68be255d6d2dff7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f68be255d6d2dff7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f68be255d6d2dff7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f68be255d6d2dff7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f68be255d6d2dff7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f68be255d6d2dff7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f68be255d6d2dff7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f68be255d6d2dff7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f68be255d6d2dff7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f68be255d6d2dff7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f68be255d6d2dff7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f68be255d6d2dff7)]
    fn rust_f68be255d6d2dff7(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f68be255d6d2dff7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f68be255d6d2dff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F68BE255D6D2DFF7,
        GROUP_NAME,
        "count_rust_cvs_bzr_hg_fossil_f68be255d6d2dff7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f68be255d6d2dff7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f68be255d6d2dff7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f68be255d6d2dff7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f68be255d6d2dff7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f68be255d6d2dff7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f68be255d6d2dff7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f68be255d6d2dff7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f68be255d6d2dff7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f68be255d6d2dff7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f68be255d6d2dff7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f68be255d6d2dff7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f68be255d6d2dff7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f68be255d6d2dff7)]
    fn reference_f68be255d6d2dff7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f68be255d6d2dff7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ff327c7944c7dd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FF327C7944C7DD5,
        GROUP_NAME,
        "count_pcre_now_today_yesterday_yesterda_4ff327c7944c7dd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ff327c7944c7dd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ff327c7944c7dd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ff327c7944c7dd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ff327c7944c7dd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ff327c7944c7dd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ff327c7944c7dd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ff327c7944c7dd5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ff327c7944c7dd5)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ff327c7944c7dd5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ff327c7944c7dd5)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ff327c7944c7dd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ff327c7944c7dd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ff327c7944c7dd5)]
    fn native_4ff327c7944c7dd5(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ff327c7944c7dd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ff327c7944c7dd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FF327C7944C7DD5,
        GROUP_NAME,
        "count_rust_now_today_yesterday_yesterda_4ff327c7944c7dd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ff327c7944c7dd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ff327c7944c7dd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ff327c7944c7dd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ff327c7944c7dd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ff327c7944c7dd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ff327c7944c7dd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ff327c7944c7dd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ff327c7944c7dd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ff327c7944c7dd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ff327c7944c7dd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ff327c7944c7dd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ff327c7944c7dd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ff327c7944c7dd5)]
    fn rust_4ff327c7944c7dd5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ff327c7944c7dd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ff327c7944c7dd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FF327C7944C7DD5,
        GROUP_NAME,
        "count_rust_now_today_yesterday_yesterda_4ff327c7944c7dd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ff327c7944c7dd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ff327c7944c7dd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ff327c7944c7dd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ff327c7944c7dd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ff327c7944c7dd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ff327c7944c7dd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ff327c7944c7dd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ff327c7944c7dd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ff327c7944c7dd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ff327c7944c7dd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ff327c7944c7dd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ff327c7944c7dd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ff327c7944c7dd5)]
    fn reference_4ff327c7944c7dd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ff327c7944c7dd5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be44320620669582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE44320620669582,
        GROUP_NAME,
        "count_pcre_http_https_www_ftp_be44320620669582"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be44320620669582)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be44320620669582)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be44320620669582)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be44320620669582)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be44320620669582)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be44320620669582)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be44320620669582)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be44320620669582)]
    #[bench::space_run(args = (8usize), setup = setup_native_be44320620669582)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be44320620669582)]
    #[bench::alternating(args = (10usize), setup = setup_native_be44320620669582)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be44320620669582)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be44320620669582)]
    fn native_be44320620669582(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be44320620669582"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be44320620669582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE44320620669582,
        GROUP_NAME,
        "count_rust_http_https_www_ftp_be44320620669582"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be44320620669582)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be44320620669582)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be44320620669582)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be44320620669582)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be44320620669582)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be44320620669582)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be44320620669582)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be44320620669582)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be44320620669582)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be44320620669582)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be44320620669582)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be44320620669582)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be44320620669582)]
    fn rust_be44320620669582(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be44320620669582"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be44320620669582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE44320620669582,
        GROUP_NAME,
        "count_rust_http_https_www_ftp_be44320620669582"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be44320620669582)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be44320620669582)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be44320620669582)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be44320620669582)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be44320620669582)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be44320620669582)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be44320620669582)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be44320620669582)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be44320620669582)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be44320620669582)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be44320620669582)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be44320620669582)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be44320620669582)]
    fn reference_be44320620669582(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be44320620669582"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18e5712c6371631b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18E5712C6371631B,
        GROUP_NAME,
        "count_rust_h_p_u_dt_18e5712c6371631b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18e5712c6371631b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18e5712c6371631b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18e5712c6371631b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18e5712c6371631b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18e5712c6371631b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18e5712c6371631b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18e5712c6371631b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18e5712c6371631b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18e5712c6371631b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18e5712c6371631b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18e5712c6371631b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18e5712c6371631b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18e5712c6371631b)]
    fn rust_18e5712c6371631b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18e5712c6371631b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18e5712c6371631b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18E5712C6371631B,
        GROUP_NAME,
        "count_rust_h_p_u_dt_18e5712c6371631b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18e5712c6371631b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18e5712c6371631b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18e5712c6371631b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18e5712c6371631b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18e5712c6371631b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18e5712c6371631b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18e5712c6371631b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18e5712c6371631b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18e5712c6371631b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18e5712c6371631b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18e5712c6371631b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18e5712c6371631b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18e5712c6371631b)]
    fn reference_18e5712c6371631b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18e5712c6371631b"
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
                criterion::BenchmarkId::new(RUST_278D732631C8786C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_278d732631c8786c(regime);
                    bencher.iter(|| rust_278d732631c8786c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_278D732631C8786C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_278d732631c8786c(regime);
                    bencher.iter(|| reference_278d732631c8786c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28D4E13E9DCC038B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28d4e13e9dcc038b(regime);
                    bencher.iter(|| native_28d4e13e9dcc038b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28D4E13E9DCC038B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28d4e13e9dcc038b(regime);
                    bencher.iter(|| rust_28d4e13e9dcc038b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28D4E13E9DCC038B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28d4e13e9dcc038b(regime);
                    bencher.iter(|| reference_28d4e13e9dcc038b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53B1D6CE7DE01C36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53b1d6ce7de01c36(regime);
                    bencher.iter(|| native_53b1d6ce7de01c36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53B1D6CE7DE01C36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53b1d6ce7de01c36(regime);
                    bencher.iter(|| rust_53b1d6ce7de01c36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53B1D6CE7DE01C36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53b1d6ce7de01c36(regime);
                    bencher.iter(|| reference_53b1d6ce7de01c36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3559079D8F86F90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3559079d8f86f90(regime);
                    bencher.iter(|| rust_b3559079d8f86f90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3559079D8F86F90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3559079d8f86f90(regime);
                    bencher.iter(|| reference_b3559079d8f86f90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7CEF33B1EDFFD81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7cef33b1edffd81(regime);
                    bencher.iter(|| rust_b7cef33b1edffd81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7CEF33B1EDFFD81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7cef33b1edffd81(regime);
                    bencher.iter(|| reference_b7cef33b1edffd81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7F0C5AF78D4A7BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7f0c5af78d4a7bd(regime);
                    bencher.iter(|| rust_d7f0c5af78d4a7bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7F0C5AF78D4A7BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7f0c5af78d4a7bd(regime);
                    bencher.iter(|| reference_d7f0c5af78d4a7bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A36B465975EC3AEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a36b465975ec3aee(regime);
                    bencher.iter(|| rust_a36b465975ec3aee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A36B465975EC3AEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a36b465975ec3aee(regime);
                    bencher.iter(|| reference_a36b465975ec3aee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18FE1D6C132F7951.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18fe1d6c132f7951(regime);
                    bencher.iter(|| native_18fe1d6c132f7951(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18FE1D6C132F7951.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18fe1d6c132f7951(regime);
                    bencher.iter(|| rust_18fe1d6c132f7951(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18FE1D6C132F7951.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18fe1d6c132f7951(regime);
                    bencher.iter(|| reference_18fe1d6c132f7951(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4EA65562A4AFAFB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ea65562a4afafb4(regime);
                    bencher.iter(|| native_4ea65562a4afafb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4EA65562A4AFAFB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ea65562a4afafb4(regime);
                    bencher.iter(|| rust_4ea65562a4afafb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4EA65562A4AFAFB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ea65562a4afafb4(regime);
                    bencher.iter(|| reference_4ea65562a4afafb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFEFB017476A604F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cfefb017476a604f(regime);
                    bencher.iter(|| rust_cfefb017476a604f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFEFB017476A604F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfefb017476a604f(regime);
                    bencher.iter(|| reference_cfefb017476a604f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36CD1003BA4AEBBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36cd1003ba4aebbf(regime);
                    bencher.iter(|| rust_36cd1003ba4aebbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36CD1003BA4AEBBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36cd1003ba4aebbf(regime);
                    bencher.iter(|| reference_36cd1003ba4aebbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_430A0DBD2D02196B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_430a0dbd2d02196b(regime);
                    bencher.iter(|| native_430a0dbd2d02196b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_430A0DBD2D02196B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_430a0dbd2d02196b(regime);
                    bencher.iter(|| rust_430a0dbd2d02196b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_430A0DBD2D02196B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_430a0dbd2d02196b(regime);
                    bencher.iter(|| reference_430a0dbd2d02196b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D4BD472175467FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d4bd472175467fc(regime);
                    bencher.iter(|| rust_5d4bd472175467fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D4BD472175467FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d4bd472175467fc(regime);
                    bencher.iter(|| reference_5d4bd472175467fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68804780F8F62A1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68804780f8f62a1b(regime);
                    bencher.iter(|| native_68804780f8f62a1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68804780F8F62A1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68804780f8f62a1b(regime);
                    bencher.iter(|| rust_68804780f8f62a1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68804780F8F62A1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68804780f8f62a1b(regime);
                    bencher.iter(|| reference_68804780f8f62a1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A0C1479DE4F8422.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a0c1479de4f8422(regime);
                    bencher.iter(|| rust_6a0c1479de4f8422(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A0C1479DE4F8422.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a0c1479de4f8422(regime);
                    bencher.iter(|| reference_6a0c1479de4f8422(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C4A45469237C3B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c4a45469237c3b1(regime);
                    bencher.iter(|| rust_9c4a45469237c3b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C4A45469237C3B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c4a45469237c3b1(regime);
                    bencher.iter(|| reference_9c4a45469237c3b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA6732A9C91DCA62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da6732a9c91dca62(regime);
                    bencher.iter(|| rust_da6732a9c91dca62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA6732A9C91DCA62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da6732a9c91dca62(regime);
                    bencher.iter(|| reference_da6732a9c91dca62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_21BB1ACAA89644C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_21bb1acaa89644c7(regime);
                    bencher.iter(|| native_21bb1acaa89644c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21BB1ACAA89644C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21bb1acaa89644c7(regime);
                    bencher.iter(|| rust_21bb1acaa89644c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21BB1ACAA89644C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21bb1acaa89644c7(regime);
                    bencher.iter(|| reference_21bb1acaa89644c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A867AF537BC9BE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a867af537bc9be8(regime);
                    bencher.iter(|| native_2a867af537bc9be8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A867AF537BC9BE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a867af537bc9be8(regime);
                    bencher.iter(|| rust_2a867af537bc9be8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A867AF537BC9BE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a867af537bc9be8(regime);
                    bencher.iter(|| reference_2a867af537bc9be8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2FE4812C362E1A40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2fe4812c362e1a40(regime);
                    bencher.iter(|| native_2fe4812c362e1a40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FE4812C362E1A40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fe4812c362e1a40(regime);
                    bencher.iter(|| rust_2fe4812c362e1a40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FE4812C362E1A40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fe4812c362e1a40(regime);
                    bencher.iter(|| reference_2fe4812c362e1a40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59DB5B605B8EA427.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59db5b605b8ea427(regime);
                    bencher.iter(|| native_59db5b605b8ea427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59DB5B605B8EA427.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59db5b605b8ea427(regime);
                    bencher.iter(|| rust_59db5b605b8ea427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59DB5B605B8EA427.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59db5b605b8ea427(regime);
                    bencher.iter(|| reference_59db5b605b8ea427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CEDA90A48A765942.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ceda90a48a765942(regime);
                    bencher.iter(|| native_ceda90a48a765942(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEDA90A48A765942.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ceda90a48a765942(regime);
                    bencher.iter(|| rust_ceda90a48a765942(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEDA90A48A765942.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ceda90a48a765942(regime);
                    bencher.iter(|| reference_ceda90a48a765942(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8514677C436475F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8514677c436475f8(regime);
                    bencher.iter(|| native_8514677c436475f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8514677C436475F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8514677c436475f8(regime);
                    bencher.iter(|| rust_8514677c436475f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8514677C436475F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8514677c436475f8(regime);
                    bencher.iter(|| reference_8514677c436475f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F002789FA994EF44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f002789fa994ef44(regime);
                    bencher.iter(|| rust_f002789fa994ef44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F002789FA994EF44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f002789fa994ef44(regime);
                    bencher.iter(|| reference_f002789fa994ef44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BE0D90C2080490E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1be0d90c2080490e(regime);
                    bencher.iter(|| rust_1be0d90c2080490e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BE0D90C2080490E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1be0d90c2080490e(regime);
                    bencher.iter(|| reference_1be0d90c2080490e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9060EB649592AEBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9060eb649592aebf(regime);
                    bencher.iter(|| rust_9060eb649592aebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9060EB649592AEBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9060eb649592aebf(regime);
                    bencher.iter(|| reference_9060eb649592aebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A4537B91D9A95EC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a4537b91d9a95ec6(regime);
                    bencher.iter(|| native_a4537b91d9a95ec6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4537B91D9A95EC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4537b91d9a95ec6(regime);
                    bencher.iter(|| rust_a4537b91d9a95ec6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4537B91D9A95EC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4537b91d9a95ec6(regime);
                    bencher.iter(|| reference_a4537b91d9a95ec6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57468C83328D94CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57468c83328d94cd(regime);
                    bencher.iter(|| native_57468c83328d94cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57468C83328D94CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57468c83328d94cd(regime);
                    bencher.iter(|| rust_57468c83328d94cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57468C83328D94CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57468c83328d94cd(regime);
                    bencher.iter(|| reference_57468c83328d94cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F68BE255D6D2DFF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f68be255d6d2dff7(regime);
                    bencher.iter(|| rust_f68be255d6d2dff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F68BE255D6D2DFF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f68be255d6d2dff7(regime);
                    bencher.iter(|| reference_f68be255d6d2dff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FF327C7944C7DD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ff327c7944c7dd5(regime);
                    bencher.iter(|| native_4ff327c7944c7dd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FF327C7944C7DD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ff327c7944c7dd5(regime);
                    bencher.iter(|| rust_4ff327c7944c7dd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FF327C7944C7DD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ff327c7944c7dd5(regime);
                    bencher.iter(|| reference_4ff327c7944c7dd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE44320620669582.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be44320620669582(regime);
                    bencher.iter(|| native_be44320620669582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE44320620669582.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be44320620669582(regime);
                    bencher.iter(|| rust_be44320620669582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE44320620669582.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be44320620669582(regime);
                    bencher.iter(|| reference_be44320620669582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18E5712C6371631B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18e5712c6371631b(regime);
                    bencher.iter(|| rust_18e5712c6371631b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18E5712C6371631B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18e5712c6371631b(regime);
                    bencher.iter(|| reference_18e5712c6371631b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_278D732631C8786C , REFERENCE_278D732631C8786C , NATIVE_28D4E13E9DCC038B , RUST_28D4E13E9DCC038B , REFERENCE_28D4E13E9DCC038B , NATIVE_53B1D6CE7DE01C36 , RUST_53B1D6CE7DE01C36 , REFERENCE_53B1D6CE7DE01C36 , RUST_B3559079D8F86F90 , REFERENCE_B3559079D8F86F90 , RUST_B7CEF33B1EDFFD81 , REFERENCE_B7CEF33B1EDFFD81 , RUST_D7F0C5AF78D4A7BD , REFERENCE_D7F0C5AF78D4A7BD , RUST_A36B465975EC3AEE , REFERENCE_A36B465975EC3AEE , NATIVE_18FE1D6C132F7951 , RUST_18FE1D6C132F7951 , REFERENCE_18FE1D6C132F7951 , NATIVE_4EA65562A4AFAFB4 , RUST_4EA65562A4AFAFB4 , REFERENCE_4EA65562A4AFAFB4 , RUST_CFEFB017476A604F , REFERENCE_CFEFB017476A604F , RUST_36CD1003BA4AEBBF , REFERENCE_36CD1003BA4AEBBF , NATIVE_430A0DBD2D02196B , RUST_430A0DBD2D02196B , REFERENCE_430A0DBD2D02196B , RUST_5D4BD472175467FC , REFERENCE_5D4BD472175467FC , NATIVE_68804780F8F62A1B , RUST_68804780F8F62A1B , REFERENCE_68804780F8F62A1B , RUST_6A0C1479DE4F8422 , REFERENCE_6A0C1479DE4F8422 , RUST_9C4A45469237C3B1 , REFERENCE_9C4A45469237C3B1 , RUST_DA6732A9C91DCA62 , REFERENCE_DA6732A9C91DCA62 , NATIVE_21BB1ACAA89644C7 , RUST_21BB1ACAA89644C7 , REFERENCE_21BB1ACAA89644C7 , NATIVE_2A867AF537BC9BE8 , RUST_2A867AF537BC9BE8 , REFERENCE_2A867AF537BC9BE8 , NATIVE_2FE4812C362E1A40 , RUST_2FE4812C362E1A40 , REFERENCE_2FE4812C362E1A40 , NATIVE_59DB5B605B8EA427 , RUST_59DB5B605B8EA427 , REFERENCE_59DB5B605B8EA427 , NATIVE_CEDA90A48A765942 , RUST_CEDA90A48A765942 , REFERENCE_CEDA90A48A765942 , NATIVE_8514677C436475F8 , RUST_8514677C436475F8 , REFERENCE_8514677C436475F8 , RUST_F002789FA994EF44 , REFERENCE_F002789FA994EF44 , RUST_1BE0D90C2080490E , REFERENCE_1BE0D90C2080490E , RUST_9060EB649592AEBF , REFERENCE_9060EB649592AEBF , NATIVE_A4537B91D9A95EC6 , RUST_A4537B91D9A95EC6 , REFERENCE_A4537B91D9A95EC6 , NATIVE_57468C83328D94CD , RUST_57468C83328D94CD , REFERENCE_57468C83328D94CD , RUST_F68BE255D6D2DFF7 , REFERENCE_F68BE255D6D2DFF7 , NATIVE_4FF327C7944C7DD5 , RUST_4FF327C7944C7DD5 , REFERENCE_4FF327C7944C7DD5 , NATIVE_BE44320620669582 , RUST_BE44320620669582 , REFERENCE_BE44320620669582 , RUST_18E5712C6371631B , REFERENCE_18E5712C6371631B] , } , } ,);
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
