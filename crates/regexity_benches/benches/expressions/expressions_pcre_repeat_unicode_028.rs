//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_028";
regexity::regex!(
    Native0,
    "\\{\\{<\\s*tabs\\s*>\\}\\}(.*?)\\{\\{<\\s*/tabs\\s*>\\}\\}",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\{\\{<\\s*tabs\\s*>\\}\\}(.*?)\\{\\{<\\s*/tabs\\s*>\\}\\}",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "<a[^>]*href=\"[^\"]*relativeUrl=(?<path>[^\"\\&]*)[^\"]*\"[^>]*>\\s*<img[^>]*>\\s*</a>",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "<a[^>]*href=\"[^\"]*relativeUrl=(?<path>[^\"\\&]*)[^\"]*\"[^>]*>\\s*<img[^>]*>\\s*</a>",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\(.*Windows NT 5\\.2.*\\)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\(.*Windows NT 5\\.2.*\\)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\(.*Mac OS 8\\.5.*\\)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\(.*Mac OS 8\\.5.*\\)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\(.*Windows NT 6\\.1.*\\)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\(.*Windows NT 6\\.1.*\\)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\(.*NetBSD.*\\)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\(.*NetBSD.*\\)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "<pre[^>]*>.*<\\/pre>", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "<pre[^>]*>.*<\\/pre>", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\(.*Linux.*\\)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\(.*Linux.*\\)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\(.*Windows CE.*\\)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\(.*Windows CE.*\\)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\(.*Mac OS 9.*\\)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\(.*Mac OS 9.*\\)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\(.*Darwin.*\\)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\(.*Darwin.*\\)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\(.*Intel.*\\)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\(.*Intel.*\\)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\(.*Windows NT 5\\.1.*\\)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\(.*Windows NT 5\\.1.*\\)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\(.*Mac OS 8\\.1.*\\)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\(.*Mac OS 8\\.1.*\\)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\(.*sun4.*\\)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\(.*sun4.*\\)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "SQLSTATE\\[23000]:.*1062 Duplicate.*product_configurator_setting\\.uniq\\.product_configurator_setting\\.prod_id\\.vers_id\\.prop_group_id'",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "SQLSTATE\\[23000]:.*1062 Duplicate.*product_configurator_setting\\.uniq\\.product_configurator_setting\\.prod_id\\.vers_id\\.prop_group_id'",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "SQLSTATE\\[23000\\]:.*1452 Cannot add or update a child row: a foreign key constraint fails.*category\\.after_category_id",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "SQLSTATE\\[23000\\]:.*1452 Cannot add or update a child row: a foreign key constraint fails.*category\\.after_category_id",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\(.*SunOS.*\\)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\(.*SunOS.*\\)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\(.*Windows NT 5.*\\)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\(.*Windows NT 5.*\\)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\(.*Win64.*\\)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\(.*Win64.*\\)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "ALTER TABLE .* ADD COLUMN.*ADD CONSTRAINT",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "ALTER TABLE .* ADD COLUMN.*ADD CONSTRAINT",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\(.*BeOS.*\\)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\(.*BeOS.*\\)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\(.*Mac OS 8\\.0.*\\)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\(.*Mac OS 8\\.0.*\\)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "SQLSTATE\\[23000\\]:.*1062 Duplicate.*file_name'",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "SQLSTATE\\[23000\\]:.*1062 Duplicate.*file_name'",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\(.*FreeBSD.*\\)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\(.*FreeBSD.*\\)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\(.*sparc.*\\)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\(.*sparc.*\\)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\(.*Windows NT 6\\.4.*\\)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\(.*Windows NT 6\\.4.*\\)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\(.*32bit.*\\)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\(.*32bit.*\\)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\(.*Mac OS 8\\.6.*\\)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\(.*Mac OS 8\\.6.*\\)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\(.*Windows NT 6\\.2.*\\)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\(.*Windows NT 6\\.2.*\\)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\(.*Solaris.*\\)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\(.*Solaris.*\\)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\(.*Macintosh.*\\)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\(.*Macintosh.*\\)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8523usize,
        id: "f7aabd2acd1217f6",
        pattern: "\\{\\{<\\s*tabs\\s*>\\}\\}(.*?)\\{\\{<\\s*/tabs\\s*>\\}\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/help/hugo_transformer.rb",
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
        index: 4354usize,
        id: "033b4eebf4859a1c",
        pattern: "<a[^>]*href=\"[^\"]*relativeUrl=(?<path>[^\"\\&]*)[^\"]*\"[^>]*>\\s*<img[^>]*>\\s*</a>",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/script/import_scripts/answerbase.rb",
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
        index: 6480usize,
        id: "031e83660a4e3ffe",
        pattern: "\\(.*Windows NT 5\\.2.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6431usize,
        id: "03a03f065aa77d10",
        pattern: "\\(.*Mac OS 8\\.5.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6482usize,
        id: "0bb0af2174129b90",
        pattern: "\\(.*Windows NT 6\\.1.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6448usize,
        id: "0be9c208cfa93d06",
        pattern: "\\(.*NetBSD.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 4445usize,
        id: "113850b88683b9f0",
        pattern: "<pre[^>]*>.*<\\/pre>",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_html2text.php",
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
        index: 6425usize,
        id: "14ef43df4e46c4aa",
        pattern: "\\(.*Linux.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6476usize,
        id: "1775a6b0eda62ffd",
        pattern: "\\(.*Windows CE.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6433usize,
        id: "1df9fb7520298c4a",
        pattern: "\\(.*Mac OS 9.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6418usize,
        id: "2a0c9be7ab2f2589",
        pattern: "\\(.*Darwin.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6424usize,
        id: "2f5d7589d6acd3a4",
        pattern: "\\(.*Intel.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6479usize,
        id: "2fd0906b93e133c7",
        pattern: "\\(.*Windows NT 5\\.1.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6430usize,
        id: "398a79dd75da5a7c",
        pattern: "\\(.*Mac OS 8\\.1.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6497usize,
        id: "4add747d39c8aecc",
        pattern: "\\(.*sun4.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 5148usize,
        id: "5d1b09be25ceb745",
        pattern: "SQLSTATE\\[23000]:.*1062 Duplicate.*product_configurator_setting\\.uniq\\.product_configurator_setting\\.prod_id\\.vers_id\\.prop_group_id'",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Content/Product/Aggregate/ProductConfiguratorSetting/ProductConfiguratorSettingExceptionHandler.php",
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
        index: 5144usize,
        id: "5e47f6bb685a6add",
        pattern: "SQLSTATE\\[23000\\]:.*1452 Cannot add or update a child row: a foreign key constraint fails.*category\\.after_category_id",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Content/Category/DataAbstractionLayer/CategoryNonExistentExceptionHandler.php",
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
        index: 6461usize,
        id: "6cc35094f09e71d8",
        pattern: "\\(.*SunOS.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6478usize,
        id: "6e63ecab0b8d7030",
        pattern: "\\(.*Windows NT 5.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6473usize,
        id: "7157e6059491f008",
        pattern: "\\(.*Win64.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 4586usize,
        id: "71c3ffcb45ce639a",
        pattern: "ALTER TABLE .* ADD COLUMN.*ADD CONSTRAINT",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/PHPStan/Rules/Migration/AddColumnRule.php",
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
        index: 6417usize,
        id: "7b979ae2704a5401",
        pattern: "\\(.*BeOS.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6429usize,
        id: "80cfc8d31607dafb",
        pattern: "\\(.*Mac OS 8\\.0.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 5137usize,
        id: "82972e4593fdcde4",
        pattern: "SQLSTATE\\[23000\\]:.*1062 Duplicate.*file_name'",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Content/ProductExport/DataAbstractionLayer/ProductExportExceptionHandler.php",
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
        index: 6419usize,
        id: "85c0d1ec01aef283",
        pattern: "\\(.*FreeBSD.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6496usize,
        id: "861403805975df09",
        pattern: "\\(.*sparc.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6485usize,
        id: "88e038ee2f72f97b",
        pattern: "\\(.*Windows NT 6\\.4.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6411usize,
        id: "8bdd7aac070b5648",
        pattern: "\\(.*32bit.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6432usize,
        id: "9358afed4e695c1d",
        pattern: "\\(.*Mac OS 8\\.6.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6483usize,
        id: "9b69200867d47a9d",
        pattern: "\\(.*Windows NT 6\\.2.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6452usize,
        id: "a2ab5487b1902ec1",
        pattern: "\\(.*Solaris.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6447usize,
        id: "a7734ad53183511e",
        pattern: "\\(.*Macintosh.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
    fn setup_rust_f7aabd2acd1217f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7AABD2ACD1217F6,
        GROUP_NAME,
        "count_rust_s_tabs_s_s_f7aabd2acd1217f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7aabd2acd1217f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7aabd2acd1217f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7aabd2acd1217f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7aabd2acd1217f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7aabd2acd1217f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7aabd2acd1217f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7aabd2acd1217f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7aabd2acd1217f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7aabd2acd1217f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7aabd2acd1217f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7aabd2acd1217f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7aabd2acd1217f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7aabd2acd1217f6)]
    fn rust_f7aabd2acd1217f6(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7aabd2acd1217f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7aabd2acd1217f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7AABD2ACD1217F6,
        GROUP_NAME,
        "count_rust_s_tabs_s_s_f7aabd2acd1217f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7aabd2acd1217f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7aabd2acd1217f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7aabd2acd1217f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7aabd2acd1217f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7aabd2acd1217f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7aabd2acd1217f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7aabd2acd1217f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7aabd2acd1217f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7aabd2acd1217f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7aabd2acd1217f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7aabd2acd1217f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7aabd2acd1217f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7aabd2acd1217f6)]
    fn reference_f7aabd2acd1217f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7aabd2acd1217f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_033b4eebf4859a1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_033B4EEBF4859A1C,
        GROUP_NAME,
        "count_pcre_a_href_relativeurl_path_033b4eebf4859a1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_033b4eebf4859a1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_033b4eebf4859a1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_033b4eebf4859a1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_033b4eebf4859a1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_033b4eebf4859a1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_033b4eebf4859a1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_033b4eebf4859a1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_033b4eebf4859a1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_033b4eebf4859a1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_033b4eebf4859a1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_033b4eebf4859a1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_033b4eebf4859a1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_033b4eebf4859a1c)]
    fn native_033b4eebf4859a1c(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_033b4eebf4859a1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_033b4eebf4859a1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_033B4EEBF4859A1C,
        GROUP_NAME,
        "count_rust_a_href_relativeurl_path_033b4eebf4859a1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_033b4eebf4859a1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_033b4eebf4859a1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_033b4eebf4859a1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_033b4eebf4859a1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_033b4eebf4859a1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_033b4eebf4859a1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_033b4eebf4859a1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_033b4eebf4859a1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_033b4eebf4859a1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_033b4eebf4859a1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_033b4eebf4859a1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_033b4eebf4859a1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_033b4eebf4859a1c)]
    fn rust_033b4eebf4859a1c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_033b4eebf4859a1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_033b4eebf4859a1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_033B4EEBF4859A1C,
        GROUP_NAME,
        "count_rust_a_href_relativeurl_path_033b4eebf4859a1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_033b4eebf4859a1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_033b4eebf4859a1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_033b4eebf4859a1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_033b4eebf4859a1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_033b4eebf4859a1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_033b4eebf4859a1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_033b4eebf4859a1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_033b4eebf4859a1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_033b4eebf4859a1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_033b4eebf4859a1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_033b4eebf4859a1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_033b4eebf4859a1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_033b4eebf4859a1c)]
    fn reference_033b4eebf4859a1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_033b4eebf4859a1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_031e83660a4e3ffe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_031E83660A4E3FFE,
        GROUP_NAME,
        "count_rust_windows_nt_5_2_031e83660a4e3ffe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_031e83660a4e3ffe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_031e83660a4e3ffe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_031e83660a4e3ffe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_031e83660a4e3ffe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_031e83660a4e3ffe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_031e83660a4e3ffe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_031e83660a4e3ffe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_031e83660a4e3ffe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_031e83660a4e3ffe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_031e83660a4e3ffe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_031e83660a4e3ffe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_031e83660a4e3ffe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_031e83660a4e3ffe)]
    fn rust_031e83660a4e3ffe(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_031e83660a4e3ffe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_031e83660a4e3ffe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_031E83660A4E3FFE,
        GROUP_NAME,
        "count_rust_windows_nt_5_2_031e83660a4e3ffe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_031e83660a4e3ffe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_031e83660a4e3ffe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_031e83660a4e3ffe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_031e83660a4e3ffe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_031e83660a4e3ffe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_031e83660a4e3ffe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_031e83660a4e3ffe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_031e83660a4e3ffe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_031e83660a4e3ffe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_031e83660a4e3ffe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_031e83660a4e3ffe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_031e83660a4e3ffe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_031e83660a4e3ffe)]
    fn reference_031e83660a4e3ffe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_031e83660a4e3ffe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03a03f065aa77d10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03A03F065AA77D10,
        GROUP_NAME,
        "count_rust_mac_os_8_5_03a03f065aa77d10"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03a03f065aa77d10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03a03f065aa77d10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03a03f065aa77d10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03a03f065aa77d10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03a03f065aa77d10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03a03f065aa77d10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03a03f065aa77d10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03a03f065aa77d10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03a03f065aa77d10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03a03f065aa77d10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03a03f065aa77d10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03a03f065aa77d10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03a03f065aa77d10)]
    fn rust_03a03f065aa77d10(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03a03f065aa77d10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03a03f065aa77d10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03A03F065AA77D10,
        GROUP_NAME,
        "count_rust_mac_os_8_5_03a03f065aa77d10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03a03f065aa77d10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03a03f065aa77d10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03a03f065aa77d10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03a03f065aa77d10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03a03f065aa77d10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03a03f065aa77d10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03a03f065aa77d10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03a03f065aa77d10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03a03f065aa77d10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03a03f065aa77d10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03a03f065aa77d10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03a03f065aa77d10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03a03f065aa77d10)]
    fn reference_03a03f065aa77d10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03a03f065aa77d10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bb0af2174129b90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BB0AF2174129B90,
        GROUP_NAME,
        "count_rust_windows_nt_6_1_0bb0af2174129b90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0bb0af2174129b90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bb0af2174129b90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bb0af2174129b90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bb0af2174129b90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bb0af2174129b90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bb0af2174129b90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bb0af2174129b90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bb0af2174129b90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bb0af2174129b90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bb0af2174129b90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bb0af2174129b90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bb0af2174129b90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bb0af2174129b90)]
    fn rust_0bb0af2174129b90(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bb0af2174129b90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bb0af2174129b90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BB0AF2174129B90,
        GROUP_NAME,
        "count_rust_windows_nt_6_1_0bb0af2174129b90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bb0af2174129b90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bb0af2174129b90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bb0af2174129b90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bb0af2174129b90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bb0af2174129b90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bb0af2174129b90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bb0af2174129b90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bb0af2174129b90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bb0af2174129b90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bb0af2174129b90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bb0af2174129b90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bb0af2174129b90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bb0af2174129b90)]
    fn reference_0bb0af2174129b90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bb0af2174129b90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0be9c208cfa93d06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BE9C208CFA93D06,
        GROUP_NAME,
        "count_rust_netbsd_0be9c208cfa93d06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0be9c208cfa93d06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0be9c208cfa93d06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0be9c208cfa93d06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0be9c208cfa93d06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0be9c208cfa93d06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0be9c208cfa93d06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0be9c208cfa93d06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0be9c208cfa93d06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0be9c208cfa93d06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0be9c208cfa93d06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0be9c208cfa93d06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0be9c208cfa93d06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0be9c208cfa93d06)]
    fn rust_0be9c208cfa93d06(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0be9c208cfa93d06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0be9c208cfa93d06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BE9C208CFA93D06,
        GROUP_NAME,
        "count_rust_netbsd_0be9c208cfa93d06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0be9c208cfa93d06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0be9c208cfa93d06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0be9c208cfa93d06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0be9c208cfa93d06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0be9c208cfa93d06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0be9c208cfa93d06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0be9c208cfa93d06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0be9c208cfa93d06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0be9c208cfa93d06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0be9c208cfa93d06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0be9c208cfa93d06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0be9c208cfa93d06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0be9c208cfa93d06)]
    fn reference_0be9c208cfa93d06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0be9c208cfa93d06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_113850b88683b9f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_113850B88683B9F0,
        GROUP_NAME,
        "count_rust_pre_pre_113850b88683b9f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_113850b88683b9f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_113850b88683b9f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_113850b88683b9f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_113850b88683b9f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_113850b88683b9f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_113850b88683b9f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_113850b88683b9f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_113850b88683b9f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_113850b88683b9f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_113850b88683b9f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_113850b88683b9f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_113850b88683b9f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_113850b88683b9f0)]
    fn rust_113850b88683b9f0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_113850b88683b9f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_113850b88683b9f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_113850B88683B9F0,
        GROUP_NAME,
        "count_rust_pre_pre_113850b88683b9f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_113850b88683b9f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_113850b88683b9f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_113850b88683b9f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_113850b88683b9f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_113850b88683b9f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_113850b88683b9f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_113850b88683b9f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_113850b88683b9f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_113850b88683b9f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_113850b88683b9f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_113850b88683b9f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_113850b88683b9f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_113850b88683b9f0)]
    fn reference_113850b88683b9f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_113850b88683b9f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14ef43df4e46c4aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_14EF43DF4E46C4AA, GROUP_NAME, "count_rust_linux_14ef43df4e46c4aa")]
    #[bench::empty(args = (0usize), setup = setup_rust_14ef43df4e46c4aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14ef43df4e46c4aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14ef43df4e46c4aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14ef43df4e46c4aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14ef43df4e46c4aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14ef43df4e46c4aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14ef43df4e46c4aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14ef43df4e46c4aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14ef43df4e46c4aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14ef43df4e46c4aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14ef43df4e46c4aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14ef43df4e46c4aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14ef43df4e46c4aa)]
    fn rust_14ef43df4e46c4aa(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14ef43df4e46c4aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14ef43df4e46c4aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14EF43DF4E46C4AA,
        GROUP_NAME,
        "count_rust_linux_14ef43df4e46c4aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14ef43df4e46c4aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14ef43df4e46c4aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14ef43df4e46c4aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14ef43df4e46c4aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14ef43df4e46c4aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14ef43df4e46c4aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14ef43df4e46c4aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14ef43df4e46c4aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14ef43df4e46c4aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14ef43df4e46c4aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14ef43df4e46c4aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14ef43df4e46c4aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14ef43df4e46c4aa)]
    fn reference_14ef43df4e46c4aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14ef43df4e46c4aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1775a6b0eda62ffd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1775A6B0EDA62FFD,
        GROUP_NAME,
        "count_rust_windows_ce_1775a6b0eda62ffd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1775a6b0eda62ffd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1775a6b0eda62ffd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1775a6b0eda62ffd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1775a6b0eda62ffd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1775a6b0eda62ffd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1775a6b0eda62ffd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1775a6b0eda62ffd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1775a6b0eda62ffd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1775a6b0eda62ffd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1775a6b0eda62ffd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1775a6b0eda62ffd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1775a6b0eda62ffd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1775a6b0eda62ffd)]
    fn rust_1775a6b0eda62ffd(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1775a6b0eda62ffd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1775a6b0eda62ffd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1775A6B0EDA62FFD,
        GROUP_NAME,
        "count_rust_windows_ce_1775a6b0eda62ffd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1775a6b0eda62ffd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1775a6b0eda62ffd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1775a6b0eda62ffd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1775a6b0eda62ffd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1775a6b0eda62ffd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1775a6b0eda62ffd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1775a6b0eda62ffd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1775a6b0eda62ffd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1775a6b0eda62ffd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1775a6b0eda62ffd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1775a6b0eda62ffd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1775a6b0eda62ffd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1775a6b0eda62ffd)]
    fn reference_1775a6b0eda62ffd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1775a6b0eda62ffd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1df9fb7520298c4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1DF9FB7520298C4A,
        GROUP_NAME,
        "count_rust_mac_os_9_1df9fb7520298c4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1df9fb7520298c4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1df9fb7520298c4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1df9fb7520298c4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1df9fb7520298c4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1df9fb7520298c4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1df9fb7520298c4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1df9fb7520298c4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1df9fb7520298c4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1df9fb7520298c4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1df9fb7520298c4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1df9fb7520298c4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1df9fb7520298c4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1df9fb7520298c4a)]
    fn rust_1df9fb7520298c4a(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1df9fb7520298c4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1df9fb7520298c4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DF9FB7520298C4A,
        GROUP_NAME,
        "count_rust_mac_os_9_1df9fb7520298c4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1df9fb7520298c4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1df9fb7520298c4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1df9fb7520298c4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1df9fb7520298c4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1df9fb7520298c4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1df9fb7520298c4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1df9fb7520298c4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1df9fb7520298c4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1df9fb7520298c4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1df9fb7520298c4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1df9fb7520298c4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1df9fb7520298c4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1df9fb7520298c4a)]
    fn reference_1df9fb7520298c4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1df9fb7520298c4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a0c9be7ab2f2589(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A0C9BE7AB2F2589,
        GROUP_NAME,
        "count_rust_darwin_2a0c9be7ab2f2589"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a0c9be7ab2f2589)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a0c9be7ab2f2589)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a0c9be7ab2f2589)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a0c9be7ab2f2589)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a0c9be7ab2f2589)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a0c9be7ab2f2589)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a0c9be7ab2f2589)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a0c9be7ab2f2589)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a0c9be7ab2f2589)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a0c9be7ab2f2589)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a0c9be7ab2f2589)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a0c9be7ab2f2589)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a0c9be7ab2f2589)]
    fn rust_2a0c9be7ab2f2589(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a0c9be7ab2f2589"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a0c9be7ab2f2589(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A0C9BE7AB2F2589,
        GROUP_NAME,
        "count_rust_darwin_2a0c9be7ab2f2589"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a0c9be7ab2f2589)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a0c9be7ab2f2589)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a0c9be7ab2f2589)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a0c9be7ab2f2589)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a0c9be7ab2f2589)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a0c9be7ab2f2589)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a0c9be7ab2f2589)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a0c9be7ab2f2589)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a0c9be7ab2f2589)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a0c9be7ab2f2589)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a0c9be7ab2f2589)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a0c9be7ab2f2589)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a0c9be7ab2f2589)]
    fn reference_2a0c9be7ab2f2589(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a0c9be7ab2f2589"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f5d7589d6acd3a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2F5D7589D6ACD3A4, GROUP_NAME, "count_rust_intel_2f5d7589d6acd3a4")]
    #[bench::empty(args = (0usize), setup = setup_rust_2f5d7589d6acd3a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f5d7589d6acd3a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f5d7589d6acd3a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f5d7589d6acd3a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f5d7589d6acd3a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f5d7589d6acd3a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f5d7589d6acd3a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f5d7589d6acd3a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f5d7589d6acd3a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f5d7589d6acd3a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f5d7589d6acd3a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f5d7589d6acd3a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f5d7589d6acd3a4)]
    fn rust_2f5d7589d6acd3a4(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f5d7589d6acd3a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f5d7589d6acd3a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F5D7589D6ACD3A4,
        GROUP_NAME,
        "count_rust_intel_2f5d7589d6acd3a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f5d7589d6acd3a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f5d7589d6acd3a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f5d7589d6acd3a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f5d7589d6acd3a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f5d7589d6acd3a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f5d7589d6acd3a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f5d7589d6acd3a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f5d7589d6acd3a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f5d7589d6acd3a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f5d7589d6acd3a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f5d7589d6acd3a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f5d7589d6acd3a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f5d7589d6acd3a4)]
    fn reference_2f5d7589d6acd3a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f5d7589d6acd3a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fd0906b93e133c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FD0906B93E133C7,
        GROUP_NAME,
        "count_rust_windows_nt_5_1_2fd0906b93e133c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2fd0906b93e133c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fd0906b93e133c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fd0906b93e133c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fd0906b93e133c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fd0906b93e133c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fd0906b93e133c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fd0906b93e133c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fd0906b93e133c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fd0906b93e133c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fd0906b93e133c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fd0906b93e133c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fd0906b93e133c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fd0906b93e133c7)]
    fn rust_2fd0906b93e133c7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fd0906b93e133c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fd0906b93e133c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FD0906B93E133C7,
        GROUP_NAME,
        "count_rust_windows_nt_5_1_2fd0906b93e133c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fd0906b93e133c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fd0906b93e133c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fd0906b93e133c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fd0906b93e133c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fd0906b93e133c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fd0906b93e133c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fd0906b93e133c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fd0906b93e133c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fd0906b93e133c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fd0906b93e133c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fd0906b93e133c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fd0906b93e133c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fd0906b93e133c7)]
    fn reference_2fd0906b93e133c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fd0906b93e133c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_398a79dd75da5a7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_398A79DD75DA5A7C,
        GROUP_NAME,
        "count_rust_mac_os_8_1_398a79dd75da5a7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_398a79dd75da5a7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_398a79dd75da5a7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_398a79dd75da5a7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_398a79dd75da5a7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_398a79dd75da5a7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_398a79dd75da5a7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_398a79dd75da5a7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_398a79dd75da5a7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_398a79dd75da5a7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_398a79dd75da5a7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_398a79dd75da5a7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_398a79dd75da5a7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_398a79dd75da5a7c)]
    fn rust_398a79dd75da5a7c(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_398a79dd75da5a7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_398a79dd75da5a7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_398A79DD75DA5A7C,
        GROUP_NAME,
        "count_rust_mac_os_8_1_398a79dd75da5a7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_398a79dd75da5a7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_398a79dd75da5a7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_398a79dd75da5a7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_398a79dd75da5a7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_398a79dd75da5a7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_398a79dd75da5a7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_398a79dd75da5a7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_398a79dd75da5a7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_398a79dd75da5a7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_398a79dd75da5a7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_398a79dd75da5a7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_398a79dd75da5a7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_398a79dd75da5a7c)]
    fn reference_398a79dd75da5a7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_398a79dd75da5a7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4add747d39c8aecc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4ADD747D39C8AECC, GROUP_NAME, "count_rust_sun4_4add747d39c8aecc")]
    #[bench::empty(args = (0usize), setup = setup_rust_4add747d39c8aecc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4add747d39c8aecc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4add747d39c8aecc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4add747d39c8aecc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4add747d39c8aecc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4add747d39c8aecc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4add747d39c8aecc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4add747d39c8aecc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4add747d39c8aecc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4add747d39c8aecc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4add747d39c8aecc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4add747d39c8aecc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4add747d39c8aecc)]
    fn rust_4add747d39c8aecc(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4add747d39c8aecc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4add747d39c8aecc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4ADD747D39C8AECC,
        GROUP_NAME,
        "count_rust_sun4_4add747d39c8aecc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4add747d39c8aecc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4add747d39c8aecc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4add747d39c8aecc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4add747d39c8aecc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4add747d39c8aecc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4add747d39c8aecc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4add747d39c8aecc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4add747d39c8aecc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4add747d39c8aecc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4add747d39c8aecc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4add747d39c8aecc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4add747d39c8aecc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4add747d39c8aecc)]
    fn reference_4add747d39c8aecc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4add747d39c8aecc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d1b09be25ceb745(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D1B09BE25CEB745,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_5d1b09be25ceb745"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d1b09be25ceb745)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d1b09be25ceb745)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d1b09be25ceb745)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d1b09be25ceb745)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d1b09be25ceb745)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d1b09be25ceb745)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d1b09be25ceb745)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d1b09be25ceb745)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d1b09be25ceb745)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d1b09be25ceb745)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d1b09be25ceb745)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d1b09be25ceb745)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d1b09be25ceb745)]
    fn rust_5d1b09be25ceb745(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d1b09be25ceb745"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d1b09be25ceb745(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D1B09BE25CEB745,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_5d1b09be25ceb745"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d1b09be25ceb745)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d1b09be25ceb745)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d1b09be25ceb745)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d1b09be25ceb745)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d1b09be25ceb745)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d1b09be25ceb745)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d1b09be25ceb745)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d1b09be25ceb745)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d1b09be25ceb745)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d1b09be25ceb745)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d1b09be25ceb745)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d1b09be25ceb745)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d1b09be25ceb745)]
    fn reference_5d1b09be25ceb745(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d1b09be25ceb745"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e47f6bb685a6add(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E47F6BB685A6ADD,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1452_cannot_5e47f6bb685a6add"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e47f6bb685a6add)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e47f6bb685a6add)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e47f6bb685a6add)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e47f6bb685a6add)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e47f6bb685a6add)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e47f6bb685a6add)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e47f6bb685a6add)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e47f6bb685a6add)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e47f6bb685a6add)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e47f6bb685a6add)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e47f6bb685a6add)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e47f6bb685a6add)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e47f6bb685a6add)]
    fn rust_5e47f6bb685a6add(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e47f6bb685a6add"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e47f6bb685a6add(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E47F6BB685A6ADD,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1452_cannot_5e47f6bb685a6add"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e47f6bb685a6add)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e47f6bb685a6add)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e47f6bb685a6add)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e47f6bb685a6add)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e47f6bb685a6add)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e47f6bb685a6add)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e47f6bb685a6add)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e47f6bb685a6add)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e47f6bb685a6add)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e47f6bb685a6add)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e47f6bb685a6add)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e47f6bb685a6add)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e47f6bb685a6add)]
    fn reference_5e47f6bb685a6add(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e47f6bb685a6add"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6cc35094f09e71d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6CC35094F09E71D8, GROUP_NAME, "count_rust_sunos_6cc35094f09e71d8")]
    #[bench::empty(args = (0usize), setup = setup_rust_6cc35094f09e71d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6cc35094f09e71d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6cc35094f09e71d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6cc35094f09e71d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6cc35094f09e71d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6cc35094f09e71d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6cc35094f09e71d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6cc35094f09e71d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6cc35094f09e71d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6cc35094f09e71d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6cc35094f09e71d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6cc35094f09e71d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6cc35094f09e71d8)]
    fn rust_6cc35094f09e71d8(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6cc35094f09e71d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6cc35094f09e71d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CC35094F09E71D8,
        GROUP_NAME,
        "count_rust_sunos_6cc35094f09e71d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6cc35094f09e71d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6cc35094f09e71d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6cc35094f09e71d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6cc35094f09e71d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6cc35094f09e71d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6cc35094f09e71d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6cc35094f09e71d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6cc35094f09e71d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6cc35094f09e71d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6cc35094f09e71d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6cc35094f09e71d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6cc35094f09e71d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6cc35094f09e71d8)]
    fn reference_6cc35094f09e71d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6cc35094f09e71d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e63ecab0b8d7030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E63ECAB0B8D7030,
        GROUP_NAME,
        "count_rust_windows_nt_5_6e63ecab0b8d7030"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e63ecab0b8d7030)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e63ecab0b8d7030)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e63ecab0b8d7030)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e63ecab0b8d7030)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e63ecab0b8d7030)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e63ecab0b8d7030)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e63ecab0b8d7030)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e63ecab0b8d7030)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e63ecab0b8d7030)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e63ecab0b8d7030)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e63ecab0b8d7030)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e63ecab0b8d7030)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e63ecab0b8d7030)]
    fn rust_6e63ecab0b8d7030(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e63ecab0b8d7030"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e63ecab0b8d7030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E63ECAB0B8D7030,
        GROUP_NAME,
        "count_rust_windows_nt_5_6e63ecab0b8d7030"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e63ecab0b8d7030)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e63ecab0b8d7030)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e63ecab0b8d7030)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e63ecab0b8d7030)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e63ecab0b8d7030)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e63ecab0b8d7030)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e63ecab0b8d7030)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e63ecab0b8d7030)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e63ecab0b8d7030)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e63ecab0b8d7030)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e63ecab0b8d7030)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e63ecab0b8d7030)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e63ecab0b8d7030)]
    fn reference_6e63ecab0b8d7030(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e63ecab0b8d7030"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7157e6059491f008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7157E6059491F008, GROUP_NAME, "count_rust_win64_7157e6059491f008")]
    #[bench::empty(args = (0usize), setup = setup_rust_7157e6059491f008)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7157e6059491f008)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7157e6059491f008)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7157e6059491f008)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7157e6059491f008)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7157e6059491f008)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7157e6059491f008)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7157e6059491f008)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7157e6059491f008)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7157e6059491f008)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7157e6059491f008)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7157e6059491f008)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7157e6059491f008)]
    fn rust_7157e6059491f008(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7157e6059491f008"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7157e6059491f008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7157E6059491F008,
        GROUP_NAME,
        "count_rust_win64_7157e6059491f008"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7157e6059491f008)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7157e6059491f008)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7157e6059491f008)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7157e6059491f008)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7157e6059491f008)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7157e6059491f008)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7157e6059491f008)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7157e6059491f008)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7157e6059491f008)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7157e6059491f008)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7157e6059491f008)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7157e6059491f008)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7157e6059491f008)]
    fn reference_7157e6059491f008(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7157e6059491f008"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71c3ffcb45ce639a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71C3FFCB45CE639A,
        GROUP_NAME,
        "count_rust_alter_table_add_column_71c3ffcb45ce639a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71c3ffcb45ce639a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71c3ffcb45ce639a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71c3ffcb45ce639a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71c3ffcb45ce639a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71c3ffcb45ce639a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71c3ffcb45ce639a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71c3ffcb45ce639a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71c3ffcb45ce639a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71c3ffcb45ce639a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71c3ffcb45ce639a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71c3ffcb45ce639a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71c3ffcb45ce639a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71c3ffcb45ce639a)]
    fn rust_71c3ffcb45ce639a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71c3ffcb45ce639a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71c3ffcb45ce639a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71C3FFCB45CE639A,
        GROUP_NAME,
        "count_rust_alter_table_add_column_71c3ffcb45ce639a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71c3ffcb45ce639a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71c3ffcb45ce639a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71c3ffcb45ce639a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71c3ffcb45ce639a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71c3ffcb45ce639a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71c3ffcb45ce639a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71c3ffcb45ce639a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71c3ffcb45ce639a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71c3ffcb45ce639a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71c3ffcb45ce639a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71c3ffcb45ce639a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71c3ffcb45ce639a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71c3ffcb45ce639a)]
    fn reference_71c3ffcb45ce639a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71c3ffcb45ce639a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b979ae2704a5401(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7B979AE2704A5401, GROUP_NAME, "count_rust_beos_7b979ae2704a5401")]
    #[bench::empty(args = (0usize), setup = setup_rust_7b979ae2704a5401)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b979ae2704a5401)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b979ae2704a5401)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b979ae2704a5401)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b979ae2704a5401)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b979ae2704a5401)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b979ae2704a5401)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b979ae2704a5401)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b979ae2704a5401)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b979ae2704a5401)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b979ae2704a5401)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b979ae2704a5401)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b979ae2704a5401)]
    fn rust_7b979ae2704a5401(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b979ae2704a5401"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b979ae2704a5401(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B979AE2704A5401,
        GROUP_NAME,
        "count_rust_beos_7b979ae2704a5401"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b979ae2704a5401)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b979ae2704a5401)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b979ae2704a5401)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b979ae2704a5401)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b979ae2704a5401)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b979ae2704a5401)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b979ae2704a5401)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b979ae2704a5401)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b979ae2704a5401)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b979ae2704a5401)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b979ae2704a5401)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b979ae2704a5401)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b979ae2704a5401)]
    fn reference_7b979ae2704a5401(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b979ae2704a5401"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80cfc8d31607dafb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80CFC8D31607DAFB,
        GROUP_NAME,
        "count_rust_mac_os_8_0_80cfc8d31607dafb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80cfc8d31607dafb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80cfc8d31607dafb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80cfc8d31607dafb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80cfc8d31607dafb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80cfc8d31607dafb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80cfc8d31607dafb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80cfc8d31607dafb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80cfc8d31607dafb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80cfc8d31607dafb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80cfc8d31607dafb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80cfc8d31607dafb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80cfc8d31607dafb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80cfc8d31607dafb)]
    fn rust_80cfc8d31607dafb(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80cfc8d31607dafb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80cfc8d31607dafb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80CFC8D31607DAFB,
        GROUP_NAME,
        "count_rust_mac_os_8_0_80cfc8d31607dafb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80cfc8d31607dafb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80cfc8d31607dafb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80cfc8d31607dafb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80cfc8d31607dafb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80cfc8d31607dafb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80cfc8d31607dafb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80cfc8d31607dafb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80cfc8d31607dafb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80cfc8d31607dafb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80cfc8d31607dafb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80cfc8d31607dafb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80cfc8d31607dafb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80cfc8d31607dafb)]
    fn reference_80cfc8d31607dafb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80cfc8d31607dafb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82972e4593fdcde4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82972E4593FDCDE4,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_82972e4593fdcde4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82972e4593fdcde4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82972e4593fdcde4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82972e4593fdcde4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82972e4593fdcde4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82972e4593fdcde4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82972e4593fdcde4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82972e4593fdcde4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82972e4593fdcde4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82972e4593fdcde4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82972e4593fdcde4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82972e4593fdcde4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82972e4593fdcde4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82972e4593fdcde4)]
    fn rust_82972e4593fdcde4(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82972e4593fdcde4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82972e4593fdcde4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82972E4593FDCDE4,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_82972e4593fdcde4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82972e4593fdcde4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82972e4593fdcde4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82972e4593fdcde4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82972e4593fdcde4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82972e4593fdcde4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82972e4593fdcde4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82972e4593fdcde4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82972e4593fdcde4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82972e4593fdcde4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82972e4593fdcde4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82972e4593fdcde4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82972e4593fdcde4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82972e4593fdcde4)]
    fn reference_82972e4593fdcde4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82972e4593fdcde4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85c0d1ec01aef283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85C0D1EC01AEF283,
        GROUP_NAME,
        "count_rust_freebsd_85c0d1ec01aef283"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85c0d1ec01aef283)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85c0d1ec01aef283)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85c0d1ec01aef283)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85c0d1ec01aef283)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85c0d1ec01aef283)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85c0d1ec01aef283)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85c0d1ec01aef283)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85c0d1ec01aef283)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85c0d1ec01aef283)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85c0d1ec01aef283)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85c0d1ec01aef283)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85c0d1ec01aef283)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85c0d1ec01aef283)]
    fn rust_85c0d1ec01aef283(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85c0d1ec01aef283"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85c0d1ec01aef283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85C0D1EC01AEF283,
        GROUP_NAME,
        "count_rust_freebsd_85c0d1ec01aef283"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85c0d1ec01aef283)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85c0d1ec01aef283)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85c0d1ec01aef283)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85c0d1ec01aef283)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85c0d1ec01aef283)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85c0d1ec01aef283)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85c0d1ec01aef283)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85c0d1ec01aef283)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85c0d1ec01aef283)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85c0d1ec01aef283)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85c0d1ec01aef283)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85c0d1ec01aef283)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85c0d1ec01aef283)]
    fn reference_85c0d1ec01aef283(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85c0d1ec01aef283"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_861403805975df09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_861403805975DF09, GROUP_NAME, "count_rust_sparc_861403805975df09")]
    #[bench::empty(args = (0usize), setup = setup_rust_861403805975df09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_861403805975df09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_861403805975df09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_861403805975df09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_861403805975df09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_861403805975df09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_861403805975df09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_861403805975df09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_861403805975df09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_861403805975df09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_861403805975df09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_861403805975df09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_861403805975df09)]
    fn rust_861403805975df09(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_861403805975df09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_861403805975df09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_861403805975DF09,
        GROUP_NAME,
        "count_rust_sparc_861403805975df09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_861403805975df09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_861403805975df09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_861403805975df09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_861403805975df09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_861403805975df09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_861403805975df09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_861403805975df09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_861403805975df09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_861403805975df09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_861403805975df09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_861403805975df09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_861403805975df09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_861403805975df09)]
    fn reference_861403805975df09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_861403805975df09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88e038ee2f72f97b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88E038EE2F72F97B,
        GROUP_NAME,
        "count_rust_windows_nt_6_4_88e038ee2f72f97b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88e038ee2f72f97b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88e038ee2f72f97b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88e038ee2f72f97b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88e038ee2f72f97b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88e038ee2f72f97b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88e038ee2f72f97b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88e038ee2f72f97b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88e038ee2f72f97b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88e038ee2f72f97b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88e038ee2f72f97b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88e038ee2f72f97b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88e038ee2f72f97b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88e038ee2f72f97b)]
    fn rust_88e038ee2f72f97b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88e038ee2f72f97b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88e038ee2f72f97b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88E038EE2F72F97B,
        GROUP_NAME,
        "count_rust_windows_nt_6_4_88e038ee2f72f97b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88e038ee2f72f97b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88e038ee2f72f97b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88e038ee2f72f97b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88e038ee2f72f97b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88e038ee2f72f97b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88e038ee2f72f97b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88e038ee2f72f97b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88e038ee2f72f97b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88e038ee2f72f97b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88e038ee2f72f97b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88e038ee2f72f97b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88e038ee2f72f97b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88e038ee2f72f97b)]
    fn reference_88e038ee2f72f97b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88e038ee2f72f97b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8bdd7aac070b5648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8BDD7AAC070B5648, GROUP_NAME, "count_rust_32bit_8bdd7aac070b5648")]
    #[bench::empty(args = (0usize), setup = setup_rust_8bdd7aac070b5648)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8bdd7aac070b5648)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8bdd7aac070b5648)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8bdd7aac070b5648)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8bdd7aac070b5648)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8bdd7aac070b5648)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8bdd7aac070b5648)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8bdd7aac070b5648)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8bdd7aac070b5648)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8bdd7aac070b5648)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8bdd7aac070b5648)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8bdd7aac070b5648)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8bdd7aac070b5648)]
    fn rust_8bdd7aac070b5648(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8bdd7aac070b5648"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8bdd7aac070b5648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BDD7AAC070B5648,
        GROUP_NAME,
        "count_rust_32bit_8bdd7aac070b5648"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8bdd7aac070b5648)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8bdd7aac070b5648)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8bdd7aac070b5648)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8bdd7aac070b5648)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8bdd7aac070b5648)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8bdd7aac070b5648)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8bdd7aac070b5648)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8bdd7aac070b5648)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8bdd7aac070b5648)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8bdd7aac070b5648)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8bdd7aac070b5648)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8bdd7aac070b5648)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8bdd7aac070b5648)]
    fn reference_8bdd7aac070b5648(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8bdd7aac070b5648"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9358afed4e695c1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9358AFED4E695C1D,
        GROUP_NAME,
        "count_rust_mac_os_8_6_9358afed4e695c1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9358afed4e695c1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9358afed4e695c1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9358afed4e695c1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9358afed4e695c1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9358afed4e695c1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9358afed4e695c1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9358afed4e695c1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9358afed4e695c1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9358afed4e695c1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9358afed4e695c1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9358afed4e695c1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9358afed4e695c1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9358afed4e695c1d)]
    fn rust_9358afed4e695c1d(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9358afed4e695c1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9358afed4e695c1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9358AFED4E695C1D,
        GROUP_NAME,
        "count_rust_mac_os_8_6_9358afed4e695c1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9358afed4e695c1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9358afed4e695c1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9358afed4e695c1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9358afed4e695c1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9358afed4e695c1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9358afed4e695c1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9358afed4e695c1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9358afed4e695c1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9358afed4e695c1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9358afed4e695c1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9358afed4e695c1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9358afed4e695c1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9358afed4e695c1d)]
    fn reference_9358afed4e695c1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9358afed4e695c1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b69200867d47a9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B69200867D47A9D,
        GROUP_NAME,
        "count_rust_windows_nt_6_2_9b69200867d47a9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b69200867d47a9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b69200867d47a9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b69200867d47a9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b69200867d47a9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b69200867d47a9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b69200867d47a9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b69200867d47a9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b69200867d47a9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b69200867d47a9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b69200867d47a9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b69200867d47a9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b69200867d47a9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b69200867d47a9d)]
    fn rust_9b69200867d47a9d(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b69200867d47a9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b69200867d47a9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B69200867D47A9D,
        GROUP_NAME,
        "count_rust_windows_nt_6_2_9b69200867d47a9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b69200867d47a9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b69200867d47a9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b69200867d47a9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b69200867d47a9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b69200867d47a9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b69200867d47a9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b69200867d47a9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b69200867d47a9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b69200867d47a9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b69200867d47a9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b69200867d47a9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b69200867d47a9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b69200867d47a9d)]
    fn reference_9b69200867d47a9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b69200867d47a9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2ab5487b1902ec1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2AB5487B1902EC1,
        GROUP_NAME,
        "count_rust_solaris_a2ab5487b1902ec1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2ab5487b1902ec1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2ab5487b1902ec1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2ab5487b1902ec1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2ab5487b1902ec1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2ab5487b1902ec1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2ab5487b1902ec1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2ab5487b1902ec1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2ab5487b1902ec1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2ab5487b1902ec1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2ab5487b1902ec1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2ab5487b1902ec1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2ab5487b1902ec1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2ab5487b1902ec1)]
    fn rust_a2ab5487b1902ec1(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2ab5487b1902ec1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2ab5487b1902ec1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2AB5487B1902EC1,
        GROUP_NAME,
        "count_rust_solaris_a2ab5487b1902ec1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2ab5487b1902ec1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2ab5487b1902ec1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2ab5487b1902ec1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2ab5487b1902ec1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2ab5487b1902ec1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2ab5487b1902ec1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2ab5487b1902ec1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2ab5487b1902ec1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2ab5487b1902ec1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2ab5487b1902ec1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2ab5487b1902ec1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2ab5487b1902ec1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2ab5487b1902ec1)]
    fn reference_a2ab5487b1902ec1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2ab5487b1902ec1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7734ad53183511e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7734AD53183511E,
        GROUP_NAME,
        "count_rust_macintosh_a7734ad53183511e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7734ad53183511e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7734ad53183511e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7734ad53183511e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7734ad53183511e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7734ad53183511e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7734ad53183511e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7734ad53183511e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7734ad53183511e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7734ad53183511e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7734ad53183511e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7734ad53183511e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7734ad53183511e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7734ad53183511e)]
    fn rust_a7734ad53183511e(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7734ad53183511e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7734ad53183511e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7734AD53183511E,
        GROUP_NAME,
        "count_rust_macintosh_a7734ad53183511e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7734ad53183511e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7734ad53183511e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7734ad53183511e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7734ad53183511e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7734ad53183511e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7734ad53183511e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7734ad53183511e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7734ad53183511e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7734ad53183511e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7734ad53183511e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7734ad53183511e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7734ad53183511e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7734ad53183511e)]
    fn reference_a7734ad53183511e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7734ad53183511e"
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
                criterion::BenchmarkId::new(RUST_F7AABD2ACD1217F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7aabd2acd1217f6(regime);
                    bencher.iter(|| rust_f7aabd2acd1217f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7AABD2ACD1217F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7aabd2acd1217f6(regime);
                    bencher.iter(|| reference_f7aabd2acd1217f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_033B4EEBF4859A1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_033b4eebf4859a1c(regime);
                    bencher.iter(|| native_033b4eebf4859a1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_033B4EEBF4859A1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_033b4eebf4859a1c(regime);
                    bencher.iter(|| rust_033b4eebf4859a1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_033B4EEBF4859A1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_033b4eebf4859a1c(regime);
                    bencher.iter(|| reference_033b4eebf4859a1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_031E83660A4E3FFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_031e83660a4e3ffe(regime);
                    bencher.iter(|| rust_031e83660a4e3ffe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_031E83660A4E3FFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_031e83660a4e3ffe(regime);
                    bencher.iter(|| reference_031e83660a4e3ffe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03A03F065AA77D10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03a03f065aa77d10(regime);
                    bencher.iter(|| rust_03a03f065aa77d10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03A03F065AA77D10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03a03f065aa77d10(regime);
                    bencher.iter(|| reference_03a03f065aa77d10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BB0AF2174129B90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bb0af2174129b90(regime);
                    bencher.iter(|| rust_0bb0af2174129b90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BB0AF2174129B90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bb0af2174129b90(regime);
                    bencher.iter(|| reference_0bb0af2174129b90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BE9C208CFA93D06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0be9c208cfa93d06(regime);
                    bencher.iter(|| rust_0be9c208cfa93d06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BE9C208CFA93D06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0be9c208cfa93d06(regime);
                    bencher.iter(|| reference_0be9c208cfa93d06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_113850B88683B9F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_113850b88683b9f0(regime);
                    bencher.iter(|| rust_113850b88683b9f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_113850B88683B9F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_113850b88683b9f0(regime);
                    bencher.iter(|| reference_113850b88683b9f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14EF43DF4E46C4AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14ef43df4e46c4aa(regime);
                    bencher.iter(|| rust_14ef43df4e46c4aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14EF43DF4E46C4AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14ef43df4e46c4aa(regime);
                    bencher.iter(|| reference_14ef43df4e46c4aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1775A6B0EDA62FFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1775a6b0eda62ffd(regime);
                    bencher.iter(|| rust_1775a6b0eda62ffd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1775A6B0EDA62FFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1775a6b0eda62ffd(regime);
                    bencher.iter(|| reference_1775a6b0eda62ffd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DF9FB7520298C4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1df9fb7520298c4a(regime);
                    bencher.iter(|| rust_1df9fb7520298c4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DF9FB7520298C4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1df9fb7520298c4a(regime);
                    bencher.iter(|| reference_1df9fb7520298c4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A0C9BE7AB2F2589.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a0c9be7ab2f2589(regime);
                    bencher.iter(|| rust_2a0c9be7ab2f2589(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A0C9BE7AB2F2589.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a0c9be7ab2f2589(regime);
                    bencher.iter(|| reference_2a0c9be7ab2f2589(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F5D7589D6ACD3A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f5d7589d6acd3a4(regime);
                    bencher.iter(|| rust_2f5d7589d6acd3a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F5D7589D6ACD3A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f5d7589d6acd3a4(regime);
                    bencher.iter(|| reference_2f5d7589d6acd3a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FD0906B93E133C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fd0906b93e133c7(regime);
                    bencher.iter(|| rust_2fd0906b93e133c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FD0906B93E133C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fd0906b93e133c7(regime);
                    bencher.iter(|| reference_2fd0906b93e133c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_398A79DD75DA5A7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_398a79dd75da5a7c(regime);
                    bencher.iter(|| rust_398a79dd75da5a7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_398A79DD75DA5A7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_398a79dd75da5a7c(regime);
                    bencher.iter(|| reference_398a79dd75da5a7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4ADD747D39C8AECC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4add747d39c8aecc(regime);
                    bencher.iter(|| rust_4add747d39c8aecc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4ADD747D39C8AECC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4add747d39c8aecc(regime);
                    bencher.iter(|| reference_4add747d39c8aecc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D1B09BE25CEB745.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d1b09be25ceb745(regime);
                    bencher.iter(|| rust_5d1b09be25ceb745(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D1B09BE25CEB745.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d1b09be25ceb745(regime);
                    bencher.iter(|| reference_5d1b09be25ceb745(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E47F6BB685A6ADD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e47f6bb685a6add(regime);
                    bencher.iter(|| rust_5e47f6bb685a6add(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E47F6BB685A6ADD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e47f6bb685a6add(regime);
                    bencher.iter(|| reference_5e47f6bb685a6add(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CC35094F09E71D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6cc35094f09e71d8(regime);
                    bencher.iter(|| rust_6cc35094f09e71d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CC35094F09E71D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6cc35094f09e71d8(regime);
                    bencher.iter(|| reference_6cc35094f09e71d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E63ECAB0B8D7030.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e63ecab0b8d7030(regime);
                    bencher.iter(|| rust_6e63ecab0b8d7030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E63ECAB0B8D7030.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e63ecab0b8d7030(regime);
                    bencher.iter(|| reference_6e63ecab0b8d7030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7157E6059491F008.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7157e6059491f008(regime);
                    bencher.iter(|| rust_7157e6059491f008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7157E6059491F008.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7157e6059491f008(regime);
                    bencher.iter(|| reference_7157e6059491f008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71C3FFCB45CE639A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71c3ffcb45ce639a(regime);
                    bencher.iter(|| rust_71c3ffcb45ce639a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71C3FFCB45CE639A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71c3ffcb45ce639a(regime);
                    bencher.iter(|| reference_71c3ffcb45ce639a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B979AE2704A5401.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b979ae2704a5401(regime);
                    bencher.iter(|| rust_7b979ae2704a5401(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B979AE2704A5401.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b979ae2704a5401(regime);
                    bencher.iter(|| reference_7b979ae2704a5401(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80CFC8D31607DAFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80cfc8d31607dafb(regime);
                    bencher.iter(|| rust_80cfc8d31607dafb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80CFC8D31607DAFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80cfc8d31607dafb(regime);
                    bencher.iter(|| reference_80cfc8d31607dafb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82972E4593FDCDE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82972e4593fdcde4(regime);
                    bencher.iter(|| rust_82972e4593fdcde4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82972E4593FDCDE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82972e4593fdcde4(regime);
                    bencher.iter(|| reference_82972e4593fdcde4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85C0D1EC01AEF283.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85c0d1ec01aef283(regime);
                    bencher.iter(|| rust_85c0d1ec01aef283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85C0D1EC01AEF283.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85c0d1ec01aef283(regime);
                    bencher.iter(|| reference_85c0d1ec01aef283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_861403805975DF09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_861403805975df09(regime);
                    bencher.iter(|| rust_861403805975df09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_861403805975DF09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_861403805975df09(regime);
                    bencher.iter(|| reference_861403805975df09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88E038EE2F72F97B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88e038ee2f72f97b(regime);
                    bencher.iter(|| rust_88e038ee2f72f97b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88E038EE2F72F97B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88e038ee2f72f97b(regime);
                    bencher.iter(|| reference_88e038ee2f72f97b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8BDD7AAC070B5648.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8bdd7aac070b5648(regime);
                    bencher.iter(|| rust_8bdd7aac070b5648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BDD7AAC070B5648.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8bdd7aac070b5648(regime);
                    bencher.iter(|| reference_8bdd7aac070b5648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9358AFED4E695C1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9358afed4e695c1d(regime);
                    bencher.iter(|| rust_9358afed4e695c1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9358AFED4E695C1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9358afed4e695c1d(regime);
                    bencher.iter(|| reference_9358afed4e695c1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B69200867D47A9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b69200867d47a9d(regime);
                    bencher.iter(|| rust_9b69200867d47a9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B69200867D47A9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b69200867d47a9d(regime);
                    bencher.iter(|| reference_9b69200867d47a9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2AB5487B1902EC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2ab5487b1902ec1(regime);
                    bencher.iter(|| rust_a2ab5487b1902ec1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2AB5487B1902EC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2ab5487b1902ec1(regime);
                    bencher.iter(|| reference_a2ab5487b1902ec1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7734AD53183511E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7734ad53183511e(regime);
                    bencher.iter(|| rust_a7734ad53183511e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7734AD53183511E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7734ad53183511e(regime);
                    bencher.iter(|| reference_a7734ad53183511e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_F7AABD2ACD1217F6 , REFERENCE_F7AABD2ACD1217F6 , NATIVE_033B4EEBF4859A1C , RUST_033B4EEBF4859A1C , REFERENCE_033B4EEBF4859A1C , RUST_031E83660A4E3FFE , REFERENCE_031E83660A4E3FFE , RUST_03A03F065AA77D10 , REFERENCE_03A03F065AA77D10 , RUST_0BB0AF2174129B90 , REFERENCE_0BB0AF2174129B90 , RUST_0BE9C208CFA93D06 , REFERENCE_0BE9C208CFA93D06 , RUST_113850B88683B9F0 , REFERENCE_113850B88683B9F0 , RUST_14EF43DF4E46C4AA , REFERENCE_14EF43DF4E46C4AA , RUST_1775A6B0EDA62FFD , REFERENCE_1775A6B0EDA62FFD , RUST_1DF9FB7520298C4A , REFERENCE_1DF9FB7520298C4A , RUST_2A0C9BE7AB2F2589 , REFERENCE_2A0C9BE7AB2F2589 , RUST_2F5D7589D6ACD3A4 , REFERENCE_2F5D7589D6ACD3A4 , RUST_2FD0906B93E133C7 , REFERENCE_2FD0906B93E133C7 , RUST_398A79DD75DA5A7C , REFERENCE_398A79DD75DA5A7C , RUST_4ADD747D39C8AECC , REFERENCE_4ADD747D39C8AECC , RUST_5D1B09BE25CEB745 , REFERENCE_5D1B09BE25CEB745 , RUST_5E47F6BB685A6ADD , REFERENCE_5E47F6BB685A6ADD , RUST_6CC35094F09E71D8 , REFERENCE_6CC35094F09E71D8 , RUST_6E63ECAB0B8D7030 , REFERENCE_6E63ECAB0B8D7030 , RUST_7157E6059491F008 , REFERENCE_7157E6059491F008 , RUST_71C3FFCB45CE639A , REFERENCE_71C3FFCB45CE639A , RUST_7B979AE2704A5401 , REFERENCE_7B979AE2704A5401 , RUST_80CFC8D31607DAFB , REFERENCE_80CFC8D31607DAFB , RUST_82972E4593FDCDE4 , REFERENCE_82972E4593FDCDE4 , RUST_85C0D1EC01AEF283 , REFERENCE_85C0D1EC01AEF283 , RUST_861403805975DF09 , REFERENCE_861403805975DF09 , RUST_88E038EE2F72F97B , REFERENCE_88E038EE2F72F97B , RUST_8BDD7AAC070B5648 , REFERENCE_8BDD7AAC070B5648 , RUST_9358AFED4E695C1D , REFERENCE_9358AFED4E695C1D , RUST_9B69200867D47A9D , REFERENCE_9B69200867D47A9D , RUST_A2AB5487B1902EC1 , REFERENCE_A2AB5487B1902EC1 , RUST_A7734AD53183511E , REFERENCE_A7734AD53183511E] , } , } ,);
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
