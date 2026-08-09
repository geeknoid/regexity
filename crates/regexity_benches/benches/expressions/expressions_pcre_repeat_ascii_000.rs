//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_000";
regexity::regex!(Native0, "([a-z0-9]:{0,1})", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([a-z0-9]:{0,1})", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(?<host>[a-f0-9]*:[a-f0-9.:]+)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(?<host>[a-f0-9]*:[a-f0-9.:]+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([-+]?0[xX][0-9a-fA-F]+N?)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([-+]?0[xX][0-9a-fA-F]+N?)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "([-+]?0[0-7]+N?)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "([-+]?0[0-7]+N?)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(upload://([a-zA-Z0-9]+)[a-zA-Z0-9\\.]*)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(upload://([a-zA-Z0-9]+)[a-zA-Z0-9\\.]*)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(/uploads/short-url/([a-zA-Z0-9]+)[a-zA-Z0-9\\.]*)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(/uploads/short-url/([a-zA-Z0-9]+)[a-zA-Z0-9\\.]*)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(@[0-9a-zA-Z\\-\\.]+)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(@[0-9a-zA-Z\\-\\.]+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(\\[[a-f0-9:]+\\])", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(\\[[a-f0-9:]+\\])", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(Silk-Accelerated=[a-z]{4,5})", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(Silk-Accelerated=[a-z]{4,5})", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(require \\$script;?)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(require \\$script;?)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(Windows ?Mobile)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(Windows ?Mobile)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(Windows ?CE)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(Windows ?CE)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "([a-z]+?){1}", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "([a-z]+?){1}", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "([- _0-9a-zA-Z\\+\\*\\(\\)\\|\\^\\[\\]\\.\\$]+)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "([- _0-9a-zA-Z\\+\\*\\(\\)\\|\\^\\[\\]\\.\\$]+)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "([A-Za-z\\.]+)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "([A-Za-z\\.]+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "([a-z0-9]{2})", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "([a-z0-9]{2})", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "([-]{5,}[A-Z0-9]+)[\\r\\n]", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "([-]{5,}[A-Z0-9]+)[\\r\\n]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(&#[0-9]+);?", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(&#[0-9]+);?", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(\\/|\\\\)(\\*\\*\\/)+", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(\\/|\\\\)(\\*\\*\\/)+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "([a-z]+)([1-9]+)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "([a-z]+)([1-9]+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "([0-9a-z+.-]+)\\/([0-9a-z+.-]+)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "([0-9a-z+.-]+)\\/([0-9a-z+.-]+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "([0-9]+)\\.([0-9]+)\\.([0-9]+)\\.([0-9]+)/([0-9]+)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "([0-9]+)\\.([0-9]+)\\.([0-9]+)\\.([0-9]+)/([0-9]+)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "([0-9]{4})([0-9]{2})([0-9]{2})T([0-9]{2}):([0-9]{2}):([0-9]{2})",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "([0-9]{4})([0-9]{2})([0-9]{2})T([0-9]{2}):([0-9]{2}):([0-9]{2})",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "([0-9]{2}):([0-9]{2})", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "([0-9]{2}):([0-9]{2})", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(Samsung)(SGH)(i[0-9]+)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(Samsung)(SGH)(i[0-9]+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(@package)[a-z _A-Z]*", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(@package)[a-z _A-Z]*", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(BytedanceWebview)\\/[a-z0-9]+", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(BytedanceWebview)\\/[a-z0-9]+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(HbbTV)/[0-9]+\\.[0-9]+\\.[0-9]+", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(HbbTV)/[0-9]+\\.[0-9]+\\.[0-9]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[#%$][A-Za-z0-9_.#%$]+", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[#%$][A-Za-z0-9_.#%$]+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "['\"][a-f0-9]{32}['\"]", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "['\"][a-f0-9]{32}['\"]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[_A-Za-z][_A-Za-z0-9]*?", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[_A-Za-z][_A-Za-z0-9]*?", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[0-9A-Za-z.-]([0-9A-Za-z.-])*", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[0-9A-Za-z.-]([0-9A-Za-z.-])*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2543usize,
        id: "2b7cc6c7d9364df7",
        pattern: "([a-z0-9]:{0,1})",
        engine: "Perl Regexp",
        url: "https://github.com/sullo/nikto/blob/312645d873478a77986627ab1fc8cffe595e85d4/program/plugins/LW2.pm",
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
        index: 1327usize,
        id: "b8413a668d7adbd4",
        pattern: "(?<host>[a-f0-9]*:[a-f0-9.:]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/middleware/host_authorization.rb",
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
        index: 2304usize,
        id: "7b88d9e34965ef29",
        pattern: "([-+]?0[xX][0-9a-fA-F]+N?)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/BetterThanTomorrow/calva/blob/4c99d3ef0415ed87eba8c657d9da1db153a461f8/clojure.tmLanguage.json",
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
        index: 2303usize,
        id: "c93912257b4986cf",
        pattern: "([-+]?0[0-7]+N?)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/BetterThanTomorrow/calva/blob/4c99d3ef0415ed87eba8c657d9da1db153a461f8/clojure.tmLanguage.json",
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
        index: 3227usize,
        id: "9eea77b104a00f9d",
        pattern: "(upload://([a-zA-Z0-9]+)[a-zA-Z0-9\\.]*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/services/inline_uploads.rb",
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
        index: 741usize,
        id: "b5e47e6e492056bb",
        pattern: "(/uploads/short-url/([a-zA-Z0-9]+)[a-zA-Z0-9\\.]*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/services/inline_uploads.rb",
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
        index: 1783usize,
        id: "2e017ac94c47565c",
        pattern: "(@[0-9a-zA-Z\\-\\.]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/send.php",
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
        index: 2686usize,
        id: "22c7a7205609c349",
        pattern: "(\\[[a-f0-9:]+\\])",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_db.php",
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
        index: 2164usize,
        id: "0cdb85d962baa41d",
        pattern: "(Silk-Accelerated=[a-z]{4,5})",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3179usize,
        id: "adf7ce1da2473cca",
        pattern: "(require \\$script;?)",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/refactor_mocks.pl",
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
        index: 2255usize,
        id: "1131d3ab58f1a1de",
        pattern: "(Windows ?Mobile)",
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
        index: 2254usize,
        id: "bfa7c2c8c9883de0",
        pattern: "(Windows ?CE)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 2569usize,
        id: "acc921ca659ba933",
        pattern: "([a-z]+?){1}",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/helpers/date_helper.php",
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
        index: 2297usize,
        id: "d8f8b5e6e99cc9a9",
        pattern: "([- _0-9a-zA-Z\\+\\*\\(\\)\\|\\^\\[\\]\\.\\$]+)",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping.pm",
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
        index: 2378usize,
        id: "db45cef1d0794291",
        pattern: "([A-Za-z\\.]+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/bin/bp_revtrans-motif",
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
        index: 2544usize,
        id: "f81e81033204369e",
        pattern: "([a-z0-9]{2})",
        engine: "Perl Regexp",
        url: "https://github.com/sullo/nikto/blob/312645d873478a77986627ab1fc8cffe595e85d4/program/plugins/LW2.pm",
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
        index: 2309usize,
        id: "3ed71afe0b8f3207",
        pattern: "([-]{5,}[A-Z0-9]+)[\\r\\n]",
        engine: "Perl Regexp",
        url: "https://github.com/sullo/nikto/blob/312645d873478a77986627ab1fc8cffe595e85d4/program/plugins/LW2.pm",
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
        index: 528usize,
        id: "861ae848155522e6",
        pattern: "(&#[0-9]+);?",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Security.php",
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
        index: 2639usize,
        id: "4f586dc07f5db51a",
        pattern: "(\\/|\\\\)(\\*\\*\\/)+",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Config/FileFilter.php",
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
        index: 2566usize,
        id: "5110a74cc9db8b2e",
        pattern: "([a-z]+)([1-9]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/functions/match.rb",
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
        index: 2345usize,
        id: "679e878a1b89ade4",
        pattern: "([0-9a-z+.-]+)\\/([0-9a-z+.-]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_mime_decode.php",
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
        index: 2327usize,
        id: "636645d9cec51e7c",
        pattern: "([0-9]+)\\.([0-9]+)\\.([0-9]+)\\.([0-9]+)/([0-9]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/IpAllowDeny.php",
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
        index: 2338usize,
        id: "28121407234ce6f9",
        pattern: "([0-9]{4})([0-9]{2})([0-9]{2})T([0-9]{2}):([0-9]{2}):([0-9]{2})",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Xmlrpc.php",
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
        index: 2337usize,
        id: "29201b1657ca4aef",
        pattern: "([0-9]{2}):([0-9]{2})",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/class-ftp.php",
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
        index: 2153usize,
        id: "85f62a049d666abe",
        pattern: "(Samsung)(SGH)(i[0-9]+)",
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
        index: 1788usize,
        id: "65def0f805332247",
        pattern: "(@package)[a-z _A-Z]*",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/API/Proxy.php",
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
        index: 1858usize,
        id: "54fb3a78de4b290a",
        pattern: "(BytedanceWebview)\\/[a-z0-9]+",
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
        index: 1971usize,
        id: "806ae4331ffac8c6",
        pattern: "(HbbTV)/[0-9]+\\.[0-9]+\\.[0-9]+",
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
        index: 5341usize,
        id: "4a52452fc52c3237",
        pattern: "[#%$][A-Za-z0-9_.#%$]+",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/MinecraftCommands/syntax-mcfunction/blob/cb179b5cad5d5add8557f32bc77f2a714f409879/mcfunction.tmLanguage.json",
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
        index: 5378usize,
        id: "2f99415e5a0676c4",
        pattern: "['\"][a-f0-9]{32}['\"]",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/tools/profiling/Db.php",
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
        index: 6124usize,
        id: "dcd45403ecd507c2",
        pattern: "[_A-Za-z][_A-Za-z0-9]*?",
        engine: "Perl Regexp",
        url: "https://github.com/beyondgrep/ack3/blob/48528db42f9b73f61b829842c4d6d0cb8fc54ced/lib/App/Ack.pm",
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
        index: 5487usize,
        id: "822e514e02fb687c",
        pattern: "[0-9A-Za-z.-]([0-9A-Za-z.-])*",
        engine: "W3C XML Schema regex",
        url: "https://github.com/ietf-wg-cellar/ebml-specification/blob/a4b3c4a88fe56ab4066e26f76691ca0c7c9274d7/EBMLSchema.xsd",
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
    fn setup_native_2b7cc6c7d9364df7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2B7CC6C7D9364DF7,
        GROUP_NAME,
        "count_pcre_a_z0_9_0_2b7cc6c7d9364df7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2b7cc6c7d9364df7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2b7cc6c7d9364df7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2b7cc6c7d9364df7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2b7cc6c7d9364df7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2b7cc6c7d9364df7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2b7cc6c7d9364df7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2b7cc6c7d9364df7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2b7cc6c7d9364df7)]
    #[bench::space_run(args = (8usize), setup = setup_native_2b7cc6c7d9364df7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2b7cc6c7d9364df7)]
    #[bench::alternating(args = (10usize), setup = setup_native_2b7cc6c7d9364df7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2b7cc6c7d9364df7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2b7cc6c7d9364df7)]
    fn native_2b7cc6c7d9364df7(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2b7cc6c7d9364df7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b7cc6c7d9364df7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B7CC6C7D9364DF7,
        GROUP_NAME,
        "count_rust_a_z0_9_0_2b7cc6c7d9364df7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b7cc6c7d9364df7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b7cc6c7d9364df7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b7cc6c7d9364df7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b7cc6c7d9364df7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b7cc6c7d9364df7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b7cc6c7d9364df7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b7cc6c7d9364df7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b7cc6c7d9364df7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b7cc6c7d9364df7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b7cc6c7d9364df7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b7cc6c7d9364df7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b7cc6c7d9364df7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b7cc6c7d9364df7)]
    fn rust_2b7cc6c7d9364df7(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b7cc6c7d9364df7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b7cc6c7d9364df7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B7CC6C7D9364DF7,
        GROUP_NAME,
        "count_rust_a_z0_9_0_2b7cc6c7d9364df7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b7cc6c7d9364df7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b7cc6c7d9364df7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b7cc6c7d9364df7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b7cc6c7d9364df7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b7cc6c7d9364df7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b7cc6c7d9364df7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b7cc6c7d9364df7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b7cc6c7d9364df7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b7cc6c7d9364df7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b7cc6c7d9364df7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b7cc6c7d9364df7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b7cc6c7d9364df7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b7cc6c7d9364df7)]
    fn reference_2b7cc6c7d9364df7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b7cc6c7d9364df7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8413a668d7adbd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8413A668D7ADBD4,
        GROUP_NAME,
        "count_pcre_host_a_f0_9_b8413a668d7adbd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8413a668d7adbd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8413a668d7adbd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8413a668d7adbd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8413a668d7adbd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8413a668d7adbd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8413a668d7adbd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8413a668d7adbd4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8413a668d7adbd4)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8413a668d7adbd4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8413a668d7adbd4)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8413a668d7adbd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8413a668d7adbd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8413a668d7adbd4)]
    fn native_b8413a668d7adbd4(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8413a668d7adbd4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8413a668d7adbd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8413A668D7ADBD4,
        GROUP_NAME,
        "count_rust_host_a_f0_9_b8413a668d7adbd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8413a668d7adbd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8413a668d7adbd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8413a668d7adbd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8413a668d7adbd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8413a668d7adbd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8413a668d7adbd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8413a668d7adbd4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8413a668d7adbd4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8413a668d7adbd4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8413a668d7adbd4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8413a668d7adbd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8413a668d7adbd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8413a668d7adbd4)]
    fn rust_b8413a668d7adbd4(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8413a668d7adbd4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8413a668d7adbd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8413A668D7ADBD4,
        GROUP_NAME,
        "count_rust_host_a_f0_9_b8413a668d7adbd4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8413a668d7adbd4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8413a668d7adbd4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8413a668d7adbd4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8413a668d7adbd4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8413a668d7adbd4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8413a668d7adbd4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8413a668d7adbd4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8413a668d7adbd4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8413a668d7adbd4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8413a668d7adbd4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8413a668d7adbd4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8413a668d7adbd4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8413a668d7adbd4)]
    fn reference_b8413a668d7adbd4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8413a668d7adbd4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b88d9e34965ef29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B88D9E34965EF29,
        GROUP_NAME,
        "count_pcre_0_xx_0_9a_7b88d9e34965ef29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b88d9e34965ef29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b88d9e34965ef29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b88d9e34965ef29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b88d9e34965ef29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b88d9e34965ef29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b88d9e34965ef29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b88d9e34965ef29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b88d9e34965ef29)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b88d9e34965ef29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b88d9e34965ef29)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b88d9e34965ef29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b88d9e34965ef29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b88d9e34965ef29)]
    fn native_7b88d9e34965ef29(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b88d9e34965ef29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b88d9e34965ef29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B88D9E34965EF29,
        GROUP_NAME,
        "count_rust_0_xx_0_9a_7b88d9e34965ef29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b88d9e34965ef29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b88d9e34965ef29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b88d9e34965ef29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b88d9e34965ef29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b88d9e34965ef29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b88d9e34965ef29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b88d9e34965ef29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b88d9e34965ef29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b88d9e34965ef29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b88d9e34965ef29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b88d9e34965ef29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b88d9e34965ef29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b88d9e34965ef29)]
    fn rust_7b88d9e34965ef29(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b88d9e34965ef29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b88d9e34965ef29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B88D9E34965EF29,
        GROUP_NAME,
        "count_rust_0_xx_0_9a_7b88d9e34965ef29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b88d9e34965ef29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b88d9e34965ef29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b88d9e34965ef29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b88d9e34965ef29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b88d9e34965ef29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b88d9e34965ef29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b88d9e34965ef29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b88d9e34965ef29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b88d9e34965ef29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b88d9e34965ef29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b88d9e34965ef29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b88d9e34965ef29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b88d9e34965ef29)]
    fn reference_7b88d9e34965ef29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b88d9e34965ef29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c93912257b4986cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C93912257B4986CF,
        GROUP_NAME,
        "count_pcre_0_0_7_n_c93912257b4986cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c93912257b4986cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c93912257b4986cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c93912257b4986cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c93912257b4986cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c93912257b4986cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c93912257b4986cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c93912257b4986cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c93912257b4986cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_c93912257b4986cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c93912257b4986cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_c93912257b4986cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c93912257b4986cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c93912257b4986cf)]
    fn native_c93912257b4986cf(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c93912257b4986cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c93912257b4986cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C93912257B4986CF,
        GROUP_NAME,
        "count_rust_0_0_7_n_c93912257b4986cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c93912257b4986cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c93912257b4986cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c93912257b4986cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c93912257b4986cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c93912257b4986cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c93912257b4986cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c93912257b4986cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c93912257b4986cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c93912257b4986cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c93912257b4986cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c93912257b4986cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c93912257b4986cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c93912257b4986cf)]
    fn rust_c93912257b4986cf(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c93912257b4986cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c93912257b4986cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C93912257B4986CF,
        GROUP_NAME,
        "count_rust_0_0_7_n_c93912257b4986cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c93912257b4986cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c93912257b4986cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c93912257b4986cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c93912257b4986cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c93912257b4986cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c93912257b4986cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c93912257b4986cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c93912257b4986cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c93912257b4986cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c93912257b4986cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c93912257b4986cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c93912257b4986cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c93912257b4986cf)]
    fn reference_c93912257b4986cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c93912257b4986cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9eea77b104a00f9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9EEA77B104A00F9D,
        GROUP_NAME,
        "count_rust_upload_a_za_z0_9eea77b104a00f9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9eea77b104a00f9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9eea77b104a00f9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9eea77b104a00f9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9eea77b104a00f9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9eea77b104a00f9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9eea77b104a00f9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9eea77b104a00f9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9eea77b104a00f9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9eea77b104a00f9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9eea77b104a00f9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9eea77b104a00f9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9eea77b104a00f9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9eea77b104a00f9d)]
    fn rust_9eea77b104a00f9d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9eea77b104a00f9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9eea77b104a00f9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9EEA77B104A00F9D,
        GROUP_NAME,
        "count_rust_upload_a_za_z0_9eea77b104a00f9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9eea77b104a00f9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9eea77b104a00f9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9eea77b104a00f9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9eea77b104a00f9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9eea77b104a00f9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9eea77b104a00f9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9eea77b104a00f9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9eea77b104a00f9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9eea77b104a00f9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9eea77b104a00f9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9eea77b104a00f9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9eea77b104a00f9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9eea77b104a00f9d)]
    fn reference_9eea77b104a00f9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9eea77b104a00f9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5e47e6e492056bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5E47E6E492056BB,
        GROUP_NAME,
        "count_rust_uploads_short_url_a_b5e47e6e492056bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5e47e6e492056bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5e47e6e492056bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5e47e6e492056bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5e47e6e492056bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5e47e6e492056bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5e47e6e492056bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5e47e6e492056bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5e47e6e492056bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5e47e6e492056bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5e47e6e492056bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5e47e6e492056bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5e47e6e492056bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5e47e6e492056bb)]
    fn rust_b5e47e6e492056bb(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5e47e6e492056bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5e47e6e492056bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5E47E6E492056BB,
        GROUP_NAME,
        "count_rust_uploads_short_url_a_b5e47e6e492056bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5e47e6e492056bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5e47e6e492056bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5e47e6e492056bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5e47e6e492056bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5e47e6e492056bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5e47e6e492056bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5e47e6e492056bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5e47e6e492056bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5e47e6e492056bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5e47e6e492056bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5e47e6e492056bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5e47e6e492056bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5e47e6e492056bb)]
    fn reference_b5e47e6e492056bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5e47e6e492056bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e017ac94c47565c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E017AC94C47565C,
        GROUP_NAME,
        "count_pcre_0_9a_za_z_2e017ac94c47565c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e017ac94c47565c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e017ac94c47565c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e017ac94c47565c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e017ac94c47565c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e017ac94c47565c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e017ac94c47565c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e017ac94c47565c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e017ac94c47565c)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e017ac94c47565c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e017ac94c47565c)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e017ac94c47565c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e017ac94c47565c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e017ac94c47565c)]
    fn native_2e017ac94c47565c(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e017ac94c47565c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e017ac94c47565c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E017AC94C47565C,
        GROUP_NAME,
        "count_rust_0_9a_za_z_2e017ac94c47565c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e017ac94c47565c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e017ac94c47565c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e017ac94c47565c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e017ac94c47565c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e017ac94c47565c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e017ac94c47565c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e017ac94c47565c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e017ac94c47565c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e017ac94c47565c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e017ac94c47565c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e017ac94c47565c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e017ac94c47565c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e017ac94c47565c)]
    fn rust_2e017ac94c47565c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e017ac94c47565c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e017ac94c47565c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E017AC94C47565C,
        GROUP_NAME,
        "count_rust_0_9a_za_z_2e017ac94c47565c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e017ac94c47565c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e017ac94c47565c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e017ac94c47565c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e017ac94c47565c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e017ac94c47565c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e017ac94c47565c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e017ac94c47565c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e017ac94c47565c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e017ac94c47565c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e017ac94c47565c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e017ac94c47565c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e017ac94c47565c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e017ac94c47565c)]
    fn reference_2e017ac94c47565c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e017ac94c47565c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22c7a7205609c349(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22C7A7205609C349,
        GROUP_NAME,
        "count_pcre_a_f0_9_22c7a7205609c349"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22c7a7205609c349)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22c7a7205609c349)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22c7a7205609c349)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22c7a7205609c349)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22c7a7205609c349)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22c7a7205609c349)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22c7a7205609c349)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22c7a7205609c349)]
    #[bench::space_run(args = (8usize), setup = setup_native_22c7a7205609c349)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22c7a7205609c349)]
    #[bench::alternating(args = (10usize), setup = setup_native_22c7a7205609c349)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22c7a7205609c349)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22c7a7205609c349)]
    fn native_22c7a7205609c349(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22c7a7205609c349"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22c7a7205609c349(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22C7A7205609C349,
        GROUP_NAME,
        "count_rust_a_f0_9_22c7a7205609c349"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22c7a7205609c349)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22c7a7205609c349)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22c7a7205609c349)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22c7a7205609c349)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22c7a7205609c349)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22c7a7205609c349)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22c7a7205609c349)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22c7a7205609c349)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22c7a7205609c349)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22c7a7205609c349)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22c7a7205609c349)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22c7a7205609c349)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22c7a7205609c349)]
    fn rust_22c7a7205609c349(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22c7a7205609c349"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22c7a7205609c349(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22C7A7205609C349,
        GROUP_NAME,
        "count_rust_a_f0_9_22c7a7205609c349"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22c7a7205609c349)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22c7a7205609c349)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22c7a7205609c349)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22c7a7205609c349)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22c7a7205609c349)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22c7a7205609c349)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22c7a7205609c349)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22c7a7205609c349)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22c7a7205609c349)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22c7a7205609c349)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22c7a7205609c349)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22c7a7205609c349)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22c7a7205609c349)]
    fn reference_22c7a7205609c349(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22c7a7205609c349"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0cdb85d962baa41d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CDB85D962BAA41D,
        GROUP_NAME,
        "count_pcre_silk_accelerated_a_z_0cdb85d962baa41d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0cdb85d962baa41d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0cdb85d962baa41d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0cdb85d962baa41d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0cdb85d962baa41d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0cdb85d962baa41d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0cdb85d962baa41d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0cdb85d962baa41d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0cdb85d962baa41d)]
    #[bench::space_run(args = (8usize), setup = setup_native_0cdb85d962baa41d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0cdb85d962baa41d)]
    #[bench::alternating(args = (10usize), setup = setup_native_0cdb85d962baa41d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0cdb85d962baa41d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0cdb85d962baa41d)]
    fn native_0cdb85d962baa41d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0cdb85d962baa41d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0cdb85d962baa41d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CDB85D962BAA41D,
        GROUP_NAME,
        "count_rust_silk_accelerated_a_z_0cdb85d962baa41d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0cdb85d962baa41d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0cdb85d962baa41d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0cdb85d962baa41d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0cdb85d962baa41d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0cdb85d962baa41d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0cdb85d962baa41d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0cdb85d962baa41d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0cdb85d962baa41d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0cdb85d962baa41d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0cdb85d962baa41d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0cdb85d962baa41d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0cdb85d962baa41d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0cdb85d962baa41d)]
    fn rust_0cdb85d962baa41d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0cdb85d962baa41d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cdb85d962baa41d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CDB85D962BAA41D,
        GROUP_NAME,
        "count_rust_silk_accelerated_a_z_0cdb85d962baa41d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cdb85d962baa41d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cdb85d962baa41d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cdb85d962baa41d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cdb85d962baa41d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cdb85d962baa41d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cdb85d962baa41d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cdb85d962baa41d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cdb85d962baa41d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cdb85d962baa41d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cdb85d962baa41d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cdb85d962baa41d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cdb85d962baa41d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cdb85d962baa41d)]
    fn reference_0cdb85d962baa41d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cdb85d962baa41d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_adf7ce1da2473cca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ADF7CE1DA2473CCA,
        GROUP_NAME,
        "count_pcre_require_script_adf7ce1da2473cca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_adf7ce1da2473cca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_adf7ce1da2473cca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_adf7ce1da2473cca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_adf7ce1da2473cca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_adf7ce1da2473cca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_adf7ce1da2473cca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_adf7ce1da2473cca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_adf7ce1da2473cca)]
    #[bench::space_run(args = (8usize), setup = setup_native_adf7ce1da2473cca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_adf7ce1da2473cca)]
    #[bench::alternating(args = (10usize), setup = setup_native_adf7ce1da2473cca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_adf7ce1da2473cca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_adf7ce1da2473cca)]
    fn native_adf7ce1da2473cca(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_adf7ce1da2473cca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_adf7ce1da2473cca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ADF7CE1DA2473CCA,
        GROUP_NAME,
        "count_rust_require_script_adf7ce1da2473cca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_adf7ce1da2473cca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_adf7ce1da2473cca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_adf7ce1da2473cca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_adf7ce1da2473cca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_adf7ce1da2473cca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_adf7ce1da2473cca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_adf7ce1da2473cca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_adf7ce1da2473cca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_adf7ce1da2473cca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_adf7ce1da2473cca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_adf7ce1da2473cca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_adf7ce1da2473cca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_adf7ce1da2473cca)]
    fn rust_adf7ce1da2473cca(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_adf7ce1da2473cca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_adf7ce1da2473cca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADF7CE1DA2473CCA,
        GROUP_NAME,
        "count_rust_require_script_adf7ce1da2473cca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_adf7ce1da2473cca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_adf7ce1da2473cca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_adf7ce1da2473cca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_adf7ce1da2473cca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_adf7ce1da2473cca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_adf7ce1da2473cca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_adf7ce1da2473cca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_adf7ce1da2473cca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_adf7ce1da2473cca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_adf7ce1da2473cca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_adf7ce1da2473cca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_adf7ce1da2473cca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_adf7ce1da2473cca)]
    fn reference_adf7ce1da2473cca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_adf7ce1da2473cca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1131d3ab58f1a1de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1131D3AB58F1A1DE,
        GROUP_NAME,
        "count_rust_windows_mobile_1131d3ab58f1a1de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1131d3ab58f1a1de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1131d3ab58f1a1de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1131d3ab58f1a1de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1131d3ab58f1a1de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1131d3ab58f1a1de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1131d3ab58f1a1de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1131d3ab58f1a1de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1131d3ab58f1a1de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1131d3ab58f1a1de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1131d3ab58f1a1de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1131d3ab58f1a1de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1131d3ab58f1a1de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1131d3ab58f1a1de)]
    fn rust_1131d3ab58f1a1de(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1131d3ab58f1a1de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1131d3ab58f1a1de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1131D3AB58F1A1DE,
        GROUP_NAME,
        "count_rust_windows_mobile_1131d3ab58f1a1de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1131d3ab58f1a1de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1131d3ab58f1a1de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1131d3ab58f1a1de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1131d3ab58f1a1de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1131d3ab58f1a1de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1131d3ab58f1a1de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1131d3ab58f1a1de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1131d3ab58f1a1de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1131d3ab58f1a1de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1131d3ab58f1a1de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1131d3ab58f1a1de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1131d3ab58f1a1de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1131d3ab58f1a1de)]
    fn reference_1131d3ab58f1a1de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1131d3ab58f1a1de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bfa7c2c8c9883de0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BFA7C2C8C9883DE0,
        GROUP_NAME,
        "count_rust_windows_ce_bfa7c2c8c9883de0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bfa7c2c8c9883de0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bfa7c2c8c9883de0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bfa7c2c8c9883de0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bfa7c2c8c9883de0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bfa7c2c8c9883de0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bfa7c2c8c9883de0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bfa7c2c8c9883de0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bfa7c2c8c9883de0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bfa7c2c8c9883de0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bfa7c2c8c9883de0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bfa7c2c8c9883de0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bfa7c2c8c9883de0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bfa7c2c8c9883de0)]
    fn rust_bfa7c2c8c9883de0(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bfa7c2c8c9883de0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bfa7c2c8c9883de0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFA7C2C8C9883DE0,
        GROUP_NAME,
        "count_rust_windows_ce_bfa7c2c8c9883de0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bfa7c2c8c9883de0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bfa7c2c8c9883de0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bfa7c2c8c9883de0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bfa7c2c8c9883de0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bfa7c2c8c9883de0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bfa7c2c8c9883de0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bfa7c2c8c9883de0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bfa7c2c8c9883de0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bfa7c2c8c9883de0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bfa7c2c8c9883de0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bfa7c2c8c9883de0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bfa7c2c8c9883de0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bfa7c2c8c9883de0)]
    fn reference_bfa7c2c8c9883de0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bfa7c2c8c9883de0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_acc921ca659ba933(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ACC921CA659BA933,
        GROUP_NAME,
        "count_pcre_a_z_1_acc921ca659ba933"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_acc921ca659ba933)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_acc921ca659ba933)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_acc921ca659ba933)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_acc921ca659ba933)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_acc921ca659ba933)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_acc921ca659ba933)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_acc921ca659ba933)]
    #[bench::zero_run(args = (7usize), setup = setup_native_acc921ca659ba933)]
    #[bench::space_run(args = (8usize), setup = setup_native_acc921ca659ba933)]
    #[bench::newline_run(args = (9usize), setup = setup_native_acc921ca659ba933)]
    #[bench::alternating(args = (10usize), setup = setup_native_acc921ca659ba933)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_acc921ca659ba933)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_acc921ca659ba933)]
    fn native_acc921ca659ba933(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_acc921ca659ba933"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acc921ca659ba933(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ACC921CA659BA933, GROUP_NAME, "count_rust_a_z_1_acc921ca659ba933")]
    #[bench::empty(args = (0usize), setup = setup_rust_acc921ca659ba933)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acc921ca659ba933)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acc921ca659ba933)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acc921ca659ba933)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acc921ca659ba933)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acc921ca659ba933)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acc921ca659ba933)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acc921ca659ba933)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acc921ca659ba933)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acc921ca659ba933)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acc921ca659ba933)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acc921ca659ba933)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acc921ca659ba933)]
    fn rust_acc921ca659ba933(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acc921ca659ba933"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acc921ca659ba933(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACC921CA659BA933,
        GROUP_NAME,
        "count_rust_a_z_1_acc921ca659ba933"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acc921ca659ba933)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acc921ca659ba933)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acc921ca659ba933)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acc921ca659ba933)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acc921ca659ba933)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acc921ca659ba933)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acc921ca659ba933)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acc921ca659ba933)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acc921ca659ba933)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acc921ca659ba933)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acc921ca659ba933)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acc921ca659ba933)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acc921ca659ba933)]
    fn reference_acc921ca659ba933(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acc921ca659ba933"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8f8b5e6e99cc9a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8F8B5E6E99CC9A9,
        GROUP_NAME,
        "count_pcre_0_9a_za_z_d8f8b5e6e99cc9a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8f8b5e6e99cc9a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8f8b5e6e99cc9a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8f8b5e6e99cc9a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8f8b5e6e99cc9a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8f8b5e6e99cc9a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8f8b5e6e99cc9a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8f8b5e6e99cc9a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8f8b5e6e99cc9a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8f8b5e6e99cc9a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8f8b5e6e99cc9a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8f8b5e6e99cc9a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8f8b5e6e99cc9a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8f8b5e6e99cc9a9)]
    fn native_d8f8b5e6e99cc9a9(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8f8b5e6e99cc9a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8f8b5e6e99cc9a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8F8B5E6E99CC9A9,
        GROUP_NAME,
        "count_rust_0_9a_za_z_d8f8b5e6e99cc9a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8f8b5e6e99cc9a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8f8b5e6e99cc9a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8f8b5e6e99cc9a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8f8b5e6e99cc9a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8f8b5e6e99cc9a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8f8b5e6e99cc9a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8f8b5e6e99cc9a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8f8b5e6e99cc9a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8f8b5e6e99cc9a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8f8b5e6e99cc9a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8f8b5e6e99cc9a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8f8b5e6e99cc9a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8f8b5e6e99cc9a9)]
    fn rust_d8f8b5e6e99cc9a9(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8f8b5e6e99cc9a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8f8b5e6e99cc9a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8F8B5E6E99CC9A9,
        GROUP_NAME,
        "count_rust_0_9a_za_z_d8f8b5e6e99cc9a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8f8b5e6e99cc9a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8f8b5e6e99cc9a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8f8b5e6e99cc9a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8f8b5e6e99cc9a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8f8b5e6e99cc9a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8f8b5e6e99cc9a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8f8b5e6e99cc9a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8f8b5e6e99cc9a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8f8b5e6e99cc9a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8f8b5e6e99cc9a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8f8b5e6e99cc9a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8f8b5e6e99cc9a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8f8b5e6e99cc9a9)]
    fn reference_d8f8b5e6e99cc9a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8f8b5e6e99cc9a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db45cef1d0794291(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB45CEF1D0794291,
        GROUP_NAME,
        "count_pcre_a_za_z_db45cef1d0794291"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db45cef1d0794291)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db45cef1d0794291)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db45cef1d0794291)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db45cef1d0794291)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db45cef1d0794291)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db45cef1d0794291)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db45cef1d0794291)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db45cef1d0794291)]
    #[bench::space_run(args = (8usize), setup = setup_native_db45cef1d0794291)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db45cef1d0794291)]
    #[bench::alternating(args = (10usize), setup = setup_native_db45cef1d0794291)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db45cef1d0794291)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db45cef1d0794291)]
    fn native_db45cef1d0794291(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db45cef1d0794291"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db45cef1d0794291(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB45CEF1D0794291,
        GROUP_NAME,
        "count_rust_a_za_z_db45cef1d0794291"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db45cef1d0794291)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db45cef1d0794291)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db45cef1d0794291)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db45cef1d0794291)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db45cef1d0794291)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db45cef1d0794291)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db45cef1d0794291)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db45cef1d0794291)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db45cef1d0794291)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db45cef1d0794291)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db45cef1d0794291)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db45cef1d0794291)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db45cef1d0794291)]
    fn rust_db45cef1d0794291(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db45cef1d0794291"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db45cef1d0794291(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB45CEF1D0794291,
        GROUP_NAME,
        "count_rust_a_za_z_db45cef1d0794291"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db45cef1d0794291)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db45cef1d0794291)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db45cef1d0794291)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db45cef1d0794291)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db45cef1d0794291)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db45cef1d0794291)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db45cef1d0794291)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db45cef1d0794291)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db45cef1d0794291)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db45cef1d0794291)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db45cef1d0794291)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db45cef1d0794291)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db45cef1d0794291)]
    fn reference_db45cef1d0794291(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db45cef1d0794291"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f81e81033204369e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F81E81033204369E,
        GROUP_NAME,
        "count_rust_a_z0_9_2_f81e81033204369e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f81e81033204369e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f81e81033204369e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f81e81033204369e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f81e81033204369e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f81e81033204369e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f81e81033204369e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f81e81033204369e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f81e81033204369e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f81e81033204369e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f81e81033204369e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f81e81033204369e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f81e81033204369e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f81e81033204369e)]
    fn rust_f81e81033204369e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f81e81033204369e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f81e81033204369e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F81E81033204369E,
        GROUP_NAME,
        "count_rust_a_z0_9_2_f81e81033204369e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f81e81033204369e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f81e81033204369e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f81e81033204369e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f81e81033204369e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f81e81033204369e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f81e81033204369e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f81e81033204369e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f81e81033204369e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f81e81033204369e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f81e81033204369e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f81e81033204369e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f81e81033204369e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f81e81033204369e)]
    fn reference_f81e81033204369e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f81e81033204369e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ed71afe0b8f3207(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3ED71AFE0B8F3207,
        GROUP_NAME,
        "count_pcre_5_a_z0_9_3ed71afe0b8f3207"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ed71afe0b8f3207)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ed71afe0b8f3207)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ed71afe0b8f3207)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ed71afe0b8f3207)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ed71afe0b8f3207)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ed71afe0b8f3207)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ed71afe0b8f3207)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ed71afe0b8f3207)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ed71afe0b8f3207)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ed71afe0b8f3207)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ed71afe0b8f3207)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ed71afe0b8f3207)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ed71afe0b8f3207)]
    fn native_3ed71afe0b8f3207(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ed71afe0b8f3207"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ed71afe0b8f3207(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3ED71AFE0B8F3207,
        GROUP_NAME,
        "count_rust_5_a_z0_9_3ed71afe0b8f3207"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ed71afe0b8f3207)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ed71afe0b8f3207)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ed71afe0b8f3207)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ed71afe0b8f3207)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ed71afe0b8f3207)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ed71afe0b8f3207)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ed71afe0b8f3207)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ed71afe0b8f3207)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ed71afe0b8f3207)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ed71afe0b8f3207)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ed71afe0b8f3207)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ed71afe0b8f3207)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ed71afe0b8f3207)]
    fn rust_3ed71afe0b8f3207(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ed71afe0b8f3207"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ed71afe0b8f3207(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3ED71AFE0B8F3207,
        GROUP_NAME,
        "count_rust_5_a_z0_9_3ed71afe0b8f3207"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ed71afe0b8f3207)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ed71afe0b8f3207)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ed71afe0b8f3207)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ed71afe0b8f3207)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ed71afe0b8f3207)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ed71afe0b8f3207)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ed71afe0b8f3207)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ed71afe0b8f3207)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ed71afe0b8f3207)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ed71afe0b8f3207)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ed71afe0b8f3207)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ed71afe0b8f3207)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ed71afe0b8f3207)]
    fn reference_3ed71afe0b8f3207(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ed71afe0b8f3207"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_861ae848155522e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_861AE848155522E6, GROUP_NAME, "count_rust_0_9_861ae848155522e6")]
    #[bench::empty(args = (0usize), setup = setup_rust_861ae848155522e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_861ae848155522e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_861ae848155522e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_861ae848155522e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_861ae848155522e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_861ae848155522e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_861ae848155522e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_861ae848155522e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_861ae848155522e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_861ae848155522e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_861ae848155522e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_861ae848155522e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_861ae848155522e6)]
    fn rust_861ae848155522e6(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_861ae848155522e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_861ae848155522e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_861AE848155522E6,
        GROUP_NAME,
        "count_rust_0_9_861ae848155522e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_861ae848155522e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_861ae848155522e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_861ae848155522e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_861ae848155522e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_861ae848155522e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_861ae848155522e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_861ae848155522e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_861ae848155522e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_861ae848155522e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_861ae848155522e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_861ae848155522e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_861ae848155522e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_861ae848155522e6)]
    fn reference_861ae848155522e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_861ae848155522e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f586dc07f5db51a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F586DC07F5DB51A,
        GROUP_NAME,
        "count_rust_pattern_4f586dc07f5db51a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f586dc07f5db51a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f586dc07f5db51a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f586dc07f5db51a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f586dc07f5db51a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f586dc07f5db51a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f586dc07f5db51a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f586dc07f5db51a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f586dc07f5db51a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f586dc07f5db51a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f586dc07f5db51a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f586dc07f5db51a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f586dc07f5db51a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f586dc07f5db51a)]
    fn rust_4f586dc07f5db51a(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f586dc07f5db51a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f586dc07f5db51a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F586DC07F5DB51A,
        GROUP_NAME,
        "count_rust_pattern_4f586dc07f5db51a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f586dc07f5db51a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f586dc07f5db51a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f586dc07f5db51a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f586dc07f5db51a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f586dc07f5db51a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f586dc07f5db51a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f586dc07f5db51a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f586dc07f5db51a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f586dc07f5db51a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f586dc07f5db51a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f586dc07f5db51a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f586dc07f5db51a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f586dc07f5db51a)]
    fn reference_4f586dc07f5db51a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f586dc07f5db51a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5110a74cc9db8b2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5110A74CC9DB8B2E,
        GROUP_NAME,
        "count_pcre_a_z_1_9_5110a74cc9db8b2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5110a74cc9db8b2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5110a74cc9db8b2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5110a74cc9db8b2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5110a74cc9db8b2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5110a74cc9db8b2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5110a74cc9db8b2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5110a74cc9db8b2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5110a74cc9db8b2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_5110a74cc9db8b2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5110a74cc9db8b2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_5110a74cc9db8b2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5110a74cc9db8b2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5110a74cc9db8b2e)]
    fn native_5110a74cc9db8b2e(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5110a74cc9db8b2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5110a74cc9db8b2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5110A74CC9DB8B2E,
        GROUP_NAME,
        "count_rust_a_z_1_9_5110a74cc9db8b2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5110a74cc9db8b2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5110a74cc9db8b2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5110a74cc9db8b2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5110a74cc9db8b2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5110a74cc9db8b2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5110a74cc9db8b2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5110a74cc9db8b2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5110a74cc9db8b2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5110a74cc9db8b2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5110a74cc9db8b2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5110a74cc9db8b2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5110a74cc9db8b2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5110a74cc9db8b2e)]
    fn rust_5110a74cc9db8b2e(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5110a74cc9db8b2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5110a74cc9db8b2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5110A74CC9DB8B2E,
        GROUP_NAME,
        "count_rust_a_z_1_9_5110a74cc9db8b2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5110a74cc9db8b2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5110a74cc9db8b2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5110a74cc9db8b2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5110a74cc9db8b2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5110a74cc9db8b2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5110a74cc9db8b2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5110a74cc9db8b2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5110a74cc9db8b2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5110a74cc9db8b2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5110a74cc9db8b2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5110a74cc9db8b2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5110a74cc9db8b2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5110a74cc9db8b2e)]
    fn reference_5110a74cc9db8b2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5110a74cc9db8b2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_679e878a1b89ade4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_679E878A1B89ADE4,
        GROUP_NAME,
        "count_rust_0_9a_z_0_679e878a1b89ade4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_679e878a1b89ade4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_679e878a1b89ade4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_679e878a1b89ade4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_679e878a1b89ade4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_679e878a1b89ade4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_679e878a1b89ade4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_679e878a1b89ade4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_679e878a1b89ade4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_679e878a1b89ade4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_679e878a1b89ade4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_679e878a1b89ade4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_679e878a1b89ade4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_679e878a1b89ade4)]
    fn rust_679e878a1b89ade4(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_679e878a1b89ade4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_679e878a1b89ade4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_679E878A1B89ADE4,
        GROUP_NAME,
        "count_rust_0_9a_z_0_679e878a1b89ade4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_679e878a1b89ade4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_679e878a1b89ade4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_679e878a1b89ade4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_679e878a1b89ade4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_679e878a1b89ade4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_679e878a1b89ade4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_679e878a1b89ade4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_679e878a1b89ade4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_679e878a1b89ade4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_679e878a1b89ade4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_679e878a1b89ade4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_679e878a1b89ade4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_679e878a1b89ade4)]
    fn reference_679e878a1b89ade4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_679e878a1b89ade4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_636645d9cec51e7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_636645D9CEC51E7C,
        GROUP_NAME,
        "count_pcre_0_9_0_9_636645d9cec51e7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_636645d9cec51e7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_636645d9cec51e7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_636645d9cec51e7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_636645d9cec51e7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_636645d9cec51e7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_636645d9cec51e7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_636645d9cec51e7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_636645d9cec51e7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_636645d9cec51e7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_636645d9cec51e7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_636645d9cec51e7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_636645d9cec51e7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_636645d9cec51e7c)]
    fn native_636645d9cec51e7c(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_636645d9cec51e7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_636645d9cec51e7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_636645D9CEC51E7C,
        GROUP_NAME,
        "count_rust_0_9_0_9_636645d9cec51e7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_636645d9cec51e7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_636645d9cec51e7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_636645d9cec51e7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_636645d9cec51e7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_636645d9cec51e7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_636645d9cec51e7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_636645d9cec51e7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_636645d9cec51e7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_636645d9cec51e7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_636645d9cec51e7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_636645d9cec51e7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_636645d9cec51e7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_636645d9cec51e7c)]
    fn rust_636645d9cec51e7c(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_636645d9cec51e7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_636645d9cec51e7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_636645D9CEC51E7C,
        GROUP_NAME,
        "count_rust_0_9_0_9_636645d9cec51e7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_636645d9cec51e7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_636645d9cec51e7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_636645d9cec51e7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_636645d9cec51e7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_636645d9cec51e7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_636645d9cec51e7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_636645d9cec51e7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_636645d9cec51e7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_636645d9cec51e7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_636645d9cec51e7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_636645d9cec51e7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_636645d9cec51e7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_636645d9cec51e7c)]
    fn reference_636645d9cec51e7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_636645d9cec51e7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28121407234ce6f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28121407234CE6F9,
        GROUP_NAME,
        "count_rust_0_9_4_0_28121407234ce6f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28121407234ce6f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28121407234ce6f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28121407234ce6f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28121407234ce6f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28121407234ce6f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28121407234ce6f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28121407234ce6f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28121407234ce6f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28121407234ce6f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28121407234ce6f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28121407234ce6f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28121407234ce6f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28121407234ce6f9)]
    fn rust_28121407234ce6f9(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28121407234ce6f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28121407234ce6f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28121407234CE6F9,
        GROUP_NAME,
        "count_rust_0_9_4_0_28121407234ce6f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28121407234ce6f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28121407234ce6f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28121407234ce6f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28121407234ce6f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28121407234ce6f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28121407234ce6f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28121407234ce6f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28121407234ce6f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28121407234ce6f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28121407234ce6f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28121407234ce6f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28121407234ce6f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28121407234ce6f9)]
    fn reference_28121407234ce6f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28121407234ce6f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29201b1657ca4aef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29201B1657CA4AEF,
        GROUP_NAME,
        "count_rust_0_9_2_0_29201b1657ca4aef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29201b1657ca4aef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29201b1657ca4aef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29201b1657ca4aef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29201b1657ca4aef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29201b1657ca4aef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29201b1657ca4aef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29201b1657ca4aef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29201b1657ca4aef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29201b1657ca4aef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29201b1657ca4aef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29201b1657ca4aef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29201b1657ca4aef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29201b1657ca4aef)]
    fn rust_29201b1657ca4aef(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29201b1657ca4aef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29201b1657ca4aef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29201B1657CA4AEF,
        GROUP_NAME,
        "count_rust_0_9_2_0_29201b1657ca4aef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29201b1657ca4aef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29201b1657ca4aef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29201b1657ca4aef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29201b1657ca4aef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29201b1657ca4aef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29201b1657ca4aef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29201b1657ca4aef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29201b1657ca4aef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29201b1657ca4aef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29201b1657ca4aef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29201b1657ca4aef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29201b1657ca4aef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29201b1657ca4aef)]
    fn reference_29201b1657ca4aef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29201b1657ca4aef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85f62a049d666abe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85F62A049D666ABE,
        GROUP_NAME,
        "count_rust_samsung_sgh_i_0_85f62a049d666abe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85f62a049d666abe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85f62a049d666abe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85f62a049d666abe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85f62a049d666abe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85f62a049d666abe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85f62a049d666abe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85f62a049d666abe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85f62a049d666abe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85f62a049d666abe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85f62a049d666abe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85f62a049d666abe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85f62a049d666abe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85f62a049d666abe)]
    fn rust_85f62a049d666abe(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85f62a049d666abe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85f62a049d666abe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85F62A049D666ABE,
        GROUP_NAME,
        "count_rust_samsung_sgh_i_0_85f62a049d666abe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85f62a049d666abe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85f62a049d666abe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85f62a049d666abe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85f62a049d666abe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85f62a049d666abe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85f62a049d666abe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85f62a049d666abe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85f62a049d666abe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85f62a049d666abe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85f62a049d666abe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85f62a049d666abe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85f62a049d666abe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85f62a049d666abe)]
    fn reference_85f62a049d666abe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85f62a049d666abe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65def0f805332247(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_65DEF0F805332247,
        GROUP_NAME,
        "count_rust_package_a_z_a_65def0f805332247"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_65def0f805332247)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65def0f805332247)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65def0f805332247)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65def0f805332247)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65def0f805332247)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65def0f805332247)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65def0f805332247)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65def0f805332247)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65def0f805332247)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65def0f805332247)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65def0f805332247)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65def0f805332247)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65def0f805332247)]
    fn rust_65def0f805332247(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65def0f805332247"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65def0f805332247(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65DEF0F805332247,
        GROUP_NAME,
        "count_rust_package_a_z_a_65def0f805332247"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65def0f805332247)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65def0f805332247)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65def0f805332247)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65def0f805332247)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65def0f805332247)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65def0f805332247)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65def0f805332247)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65def0f805332247)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65def0f805332247)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65def0f805332247)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65def0f805332247)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65def0f805332247)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65def0f805332247)]
    fn reference_65def0f805332247(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65def0f805332247"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54fb3a78de4b290a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54FB3A78DE4B290A,
        GROUP_NAME,
        "count_rust_bytedancewebview_a_z0_9_54fb3a78de4b290a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54fb3a78de4b290a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54fb3a78de4b290a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54fb3a78de4b290a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54fb3a78de4b290a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54fb3a78de4b290a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54fb3a78de4b290a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54fb3a78de4b290a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54fb3a78de4b290a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54fb3a78de4b290a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54fb3a78de4b290a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54fb3a78de4b290a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54fb3a78de4b290a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54fb3a78de4b290a)]
    fn rust_54fb3a78de4b290a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54fb3a78de4b290a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54fb3a78de4b290a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54FB3A78DE4B290A,
        GROUP_NAME,
        "count_rust_bytedancewebview_a_z0_9_54fb3a78de4b290a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54fb3a78de4b290a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54fb3a78de4b290a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54fb3a78de4b290a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54fb3a78de4b290a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54fb3a78de4b290a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54fb3a78de4b290a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54fb3a78de4b290a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54fb3a78de4b290a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54fb3a78de4b290a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54fb3a78de4b290a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54fb3a78de4b290a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54fb3a78de4b290a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54fb3a78de4b290a)]
    fn reference_54fb3a78de4b290a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54fb3a78de4b290a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_806ae4331ffac8c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_806AE4331FFAC8C6,
        GROUP_NAME,
        "count_rust_hbbtv_0_9_0_806ae4331ffac8c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_806ae4331ffac8c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_806ae4331ffac8c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_806ae4331ffac8c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_806ae4331ffac8c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_806ae4331ffac8c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_806ae4331ffac8c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_806ae4331ffac8c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_806ae4331ffac8c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_806ae4331ffac8c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_806ae4331ffac8c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_806ae4331ffac8c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_806ae4331ffac8c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_806ae4331ffac8c6)]
    fn rust_806ae4331ffac8c6(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_806ae4331ffac8c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_806ae4331ffac8c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_806AE4331FFAC8C6,
        GROUP_NAME,
        "count_rust_hbbtv_0_9_0_806ae4331ffac8c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_806ae4331ffac8c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_806ae4331ffac8c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_806ae4331ffac8c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_806ae4331ffac8c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_806ae4331ffac8c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_806ae4331ffac8c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_806ae4331ffac8c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_806ae4331ffac8c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_806ae4331ffac8c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_806ae4331ffac8c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_806ae4331ffac8c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_806ae4331ffac8c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_806ae4331ffac8c6)]
    fn reference_806ae4331ffac8c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_806ae4331ffac8c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a52452fc52c3237(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A52452FC52C3237,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4a52452fc52c3237"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a52452fc52c3237)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a52452fc52c3237)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a52452fc52c3237)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a52452fc52c3237)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a52452fc52c3237)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a52452fc52c3237)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a52452fc52c3237)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a52452fc52c3237)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a52452fc52c3237)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a52452fc52c3237)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a52452fc52c3237)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a52452fc52c3237)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a52452fc52c3237)]
    fn rust_4a52452fc52c3237(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a52452fc52c3237"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a52452fc52c3237(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A52452FC52C3237,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4a52452fc52c3237"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a52452fc52c3237)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a52452fc52c3237)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a52452fc52c3237)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a52452fc52c3237)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a52452fc52c3237)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a52452fc52c3237)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a52452fc52c3237)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a52452fc52c3237)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a52452fc52c3237)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a52452fc52c3237)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a52452fc52c3237)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a52452fc52c3237)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a52452fc52c3237)]
    fn reference_4a52452fc52c3237(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a52452fc52c3237"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f99415e5a0676c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F99415E5A0676C4,
        GROUP_NAME,
        "count_rust_a_f0_9_32_2f99415e5a0676c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f99415e5a0676c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f99415e5a0676c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f99415e5a0676c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f99415e5a0676c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f99415e5a0676c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f99415e5a0676c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f99415e5a0676c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f99415e5a0676c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f99415e5a0676c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f99415e5a0676c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f99415e5a0676c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f99415e5a0676c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f99415e5a0676c4)]
    fn rust_2f99415e5a0676c4(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f99415e5a0676c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f99415e5a0676c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F99415E5A0676C4,
        GROUP_NAME,
        "count_rust_a_f0_9_32_2f99415e5a0676c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f99415e5a0676c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f99415e5a0676c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f99415e5a0676c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f99415e5a0676c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f99415e5a0676c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f99415e5a0676c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f99415e5a0676c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f99415e5a0676c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f99415e5a0676c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f99415e5a0676c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f99415e5a0676c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f99415e5a0676c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f99415e5a0676c4)]
    fn reference_2f99415e5a0676c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f99415e5a0676c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcd45403ecd507c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCD45403ECD507C2,
        GROUP_NAME,
        "count_rust_a_za_z_a_dcd45403ecd507c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dcd45403ecd507c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcd45403ecd507c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcd45403ecd507c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcd45403ecd507c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcd45403ecd507c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcd45403ecd507c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcd45403ecd507c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcd45403ecd507c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcd45403ecd507c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcd45403ecd507c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcd45403ecd507c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcd45403ecd507c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcd45403ecd507c2)]
    fn rust_dcd45403ecd507c2(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcd45403ecd507c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcd45403ecd507c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCD45403ECD507C2,
        GROUP_NAME,
        "count_rust_a_za_z_a_dcd45403ecd507c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcd45403ecd507c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcd45403ecd507c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcd45403ecd507c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcd45403ecd507c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcd45403ecd507c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcd45403ecd507c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcd45403ecd507c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcd45403ecd507c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcd45403ecd507c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcd45403ecd507c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcd45403ecd507c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcd45403ecd507c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcd45403ecd507c2)]
    fn reference_dcd45403ecd507c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcd45403ecd507c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_822e514e02fb687c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_822E514E02FB687C,
        GROUP_NAME,
        "count_rust_0_9a_za_z_822e514e02fb687c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_822e514e02fb687c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_822e514e02fb687c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_822e514e02fb687c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_822e514e02fb687c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_822e514e02fb687c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_822e514e02fb687c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_822e514e02fb687c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_822e514e02fb687c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_822e514e02fb687c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_822e514e02fb687c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_822e514e02fb687c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_822e514e02fb687c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_822e514e02fb687c)]
    fn rust_822e514e02fb687c(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_822e514e02fb687c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_822e514e02fb687c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_822E514E02FB687C,
        GROUP_NAME,
        "count_rust_0_9a_za_z_822e514e02fb687c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_822e514e02fb687c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_822e514e02fb687c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_822e514e02fb687c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_822e514e02fb687c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_822e514e02fb687c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_822e514e02fb687c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_822e514e02fb687c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_822e514e02fb687c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_822e514e02fb687c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_822e514e02fb687c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_822e514e02fb687c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_822e514e02fb687c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_822e514e02fb687c)]
    fn reference_822e514e02fb687c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_822e514e02fb687c"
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
                criterion::BenchmarkId::new(NATIVE_2B7CC6C7D9364DF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2b7cc6c7d9364df7(regime);
                    bencher.iter(|| native_2b7cc6c7d9364df7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B7CC6C7D9364DF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b7cc6c7d9364df7(regime);
                    bencher.iter(|| rust_2b7cc6c7d9364df7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B7CC6C7D9364DF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b7cc6c7d9364df7(regime);
                    bencher.iter(|| reference_2b7cc6c7d9364df7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8413A668D7ADBD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8413a668d7adbd4(regime);
                    bencher.iter(|| native_b8413a668d7adbd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8413A668D7ADBD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8413a668d7adbd4(regime);
                    bencher.iter(|| rust_b8413a668d7adbd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8413A668D7ADBD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8413a668d7adbd4(regime);
                    bencher.iter(|| reference_b8413a668d7adbd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B88D9E34965EF29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b88d9e34965ef29(regime);
                    bencher.iter(|| native_7b88d9e34965ef29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B88D9E34965EF29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b88d9e34965ef29(regime);
                    bencher.iter(|| rust_7b88d9e34965ef29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B88D9E34965EF29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b88d9e34965ef29(regime);
                    bencher.iter(|| reference_7b88d9e34965ef29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C93912257B4986CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c93912257b4986cf(regime);
                    bencher.iter(|| native_c93912257b4986cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C93912257B4986CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c93912257b4986cf(regime);
                    bencher.iter(|| rust_c93912257b4986cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C93912257B4986CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c93912257b4986cf(regime);
                    bencher.iter(|| reference_c93912257b4986cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9EEA77B104A00F9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9eea77b104a00f9d(regime);
                    bencher.iter(|| rust_9eea77b104a00f9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9EEA77B104A00F9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9eea77b104a00f9d(regime);
                    bencher.iter(|| reference_9eea77b104a00f9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5E47E6E492056BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5e47e6e492056bb(regime);
                    bencher.iter(|| rust_b5e47e6e492056bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5E47E6E492056BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5e47e6e492056bb(regime);
                    bencher.iter(|| reference_b5e47e6e492056bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E017AC94C47565C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e017ac94c47565c(regime);
                    bencher.iter(|| native_2e017ac94c47565c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E017AC94C47565C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e017ac94c47565c(regime);
                    bencher.iter(|| rust_2e017ac94c47565c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E017AC94C47565C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e017ac94c47565c(regime);
                    bencher.iter(|| reference_2e017ac94c47565c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22C7A7205609C349.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22c7a7205609c349(regime);
                    bencher.iter(|| native_22c7a7205609c349(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22C7A7205609C349.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22c7a7205609c349(regime);
                    bencher.iter(|| rust_22c7a7205609c349(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22C7A7205609C349.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22c7a7205609c349(regime);
                    bencher.iter(|| reference_22c7a7205609c349(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CDB85D962BAA41D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0cdb85d962baa41d(regime);
                    bencher.iter(|| native_0cdb85d962baa41d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CDB85D962BAA41D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0cdb85d962baa41d(regime);
                    bencher.iter(|| rust_0cdb85d962baa41d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CDB85D962BAA41D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cdb85d962baa41d(regime);
                    bencher.iter(|| reference_0cdb85d962baa41d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ADF7CE1DA2473CCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_adf7ce1da2473cca(regime);
                    bencher.iter(|| native_adf7ce1da2473cca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADF7CE1DA2473CCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_adf7ce1da2473cca(regime);
                    bencher.iter(|| rust_adf7ce1da2473cca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADF7CE1DA2473CCA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_adf7ce1da2473cca(regime);
                    bencher.iter(|| reference_adf7ce1da2473cca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1131D3AB58F1A1DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1131d3ab58f1a1de(regime);
                    bencher.iter(|| rust_1131d3ab58f1a1de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1131D3AB58F1A1DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1131d3ab58f1a1de(regime);
                    bencher.iter(|| reference_1131d3ab58f1a1de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFA7C2C8C9883DE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bfa7c2c8c9883de0(regime);
                    bencher.iter(|| rust_bfa7c2c8c9883de0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFA7C2C8C9883DE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bfa7c2c8c9883de0(regime);
                    bencher.iter(|| reference_bfa7c2c8c9883de0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ACC921CA659BA933.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_acc921ca659ba933(regime);
                    bencher.iter(|| native_acc921ca659ba933(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACC921CA659BA933.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acc921ca659ba933(regime);
                    bencher.iter(|| rust_acc921ca659ba933(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACC921CA659BA933.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acc921ca659ba933(regime);
                    bencher.iter(|| reference_acc921ca659ba933(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8F8B5E6E99CC9A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8f8b5e6e99cc9a9(regime);
                    bencher.iter(|| native_d8f8b5e6e99cc9a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8F8B5E6E99CC9A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8f8b5e6e99cc9a9(regime);
                    bencher.iter(|| rust_d8f8b5e6e99cc9a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8F8B5E6E99CC9A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8f8b5e6e99cc9a9(regime);
                    bencher.iter(|| reference_d8f8b5e6e99cc9a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB45CEF1D0794291.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db45cef1d0794291(regime);
                    bencher.iter(|| native_db45cef1d0794291(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB45CEF1D0794291.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db45cef1d0794291(regime);
                    bencher.iter(|| rust_db45cef1d0794291(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB45CEF1D0794291.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db45cef1d0794291(regime);
                    bencher.iter(|| reference_db45cef1d0794291(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F81E81033204369E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f81e81033204369e(regime);
                    bencher.iter(|| rust_f81e81033204369e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F81E81033204369E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f81e81033204369e(regime);
                    bencher.iter(|| reference_f81e81033204369e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3ED71AFE0B8F3207.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ed71afe0b8f3207(regime);
                    bencher.iter(|| native_3ed71afe0b8f3207(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3ED71AFE0B8F3207.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ed71afe0b8f3207(regime);
                    bencher.iter(|| rust_3ed71afe0b8f3207(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3ED71AFE0B8F3207.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ed71afe0b8f3207(regime);
                    bencher.iter(|| reference_3ed71afe0b8f3207(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_861AE848155522E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_861ae848155522e6(regime);
                    bencher.iter(|| rust_861ae848155522e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_861AE848155522E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_861ae848155522e6(regime);
                    bencher.iter(|| reference_861ae848155522e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F586DC07F5DB51A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f586dc07f5db51a(regime);
                    bencher.iter(|| rust_4f586dc07f5db51a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F586DC07F5DB51A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f586dc07f5db51a(regime);
                    bencher.iter(|| reference_4f586dc07f5db51a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5110A74CC9DB8B2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5110a74cc9db8b2e(regime);
                    bencher.iter(|| native_5110a74cc9db8b2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5110A74CC9DB8B2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5110a74cc9db8b2e(regime);
                    bencher.iter(|| rust_5110a74cc9db8b2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5110A74CC9DB8B2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5110a74cc9db8b2e(regime);
                    bencher.iter(|| reference_5110a74cc9db8b2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_679E878A1B89ADE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_679e878a1b89ade4(regime);
                    bencher.iter(|| rust_679e878a1b89ade4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_679E878A1B89ADE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_679e878a1b89ade4(regime);
                    bencher.iter(|| reference_679e878a1b89ade4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_636645D9CEC51E7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_636645d9cec51e7c(regime);
                    bencher.iter(|| native_636645d9cec51e7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_636645D9CEC51E7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_636645d9cec51e7c(regime);
                    bencher.iter(|| rust_636645d9cec51e7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_636645D9CEC51E7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_636645d9cec51e7c(regime);
                    bencher.iter(|| reference_636645d9cec51e7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28121407234CE6F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28121407234ce6f9(regime);
                    bencher.iter(|| rust_28121407234ce6f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28121407234CE6F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28121407234ce6f9(regime);
                    bencher.iter(|| reference_28121407234ce6f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29201B1657CA4AEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29201b1657ca4aef(regime);
                    bencher.iter(|| rust_29201b1657ca4aef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29201B1657CA4AEF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29201b1657ca4aef(regime);
                    bencher.iter(|| reference_29201b1657ca4aef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85F62A049D666ABE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85f62a049d666abe(regime);
                    bencher.iter(|| rust_85f62a049d666abe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85F62A049D666ABE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85f62a049d666abe(regime);
                    bencher.iter(|| reference_85f62a049d666abe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65DEF0F805332247.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65def0f805332247(regime);
                    bencher.iter(|| rust_65def0f805332247(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65DEF0F805332247.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65def0f805332247(regime);
                    bencher.iter(|| reference_65def0f805332247(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54FB3A78DE4B290A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54fb3a78de4b290a(regime);
                    bencher.iter(|| rust_54fb3a78de4b290a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54FB3A78DE4B290A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54fb3a78de4b290a(regime);
                    bencher.iter(|| reference_54fb3a78de4b290a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_806AE4331FFAC8C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_806ae4331ffac8c6(regime);
                    bencher.iter(|| rust_806ae4331ffac8c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_806AE4331FFAC8C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_806ae4331ffac8c6(regime);
                    bencher.iter(|| reference_806ae4331ffac8c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A52452FC52C3237.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a52452fc52c3237(regime);
                    bencher.iter(|| rust_4a52452fc52c3237(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A52452FC52C3237.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a52452fc52c3237(regime);
                    bencher.iter(|| reference_4a52452fc52c3237(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F99415E5A0676C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f99415e5a0676c4(regime);
                    bencher.iter(|| rust_2f99415e5a0676c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F99415E5A0676C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f99415e5a0676c4(regime);
                    bencher.iter(|| reference_2f99415e5a0676c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCD45403ECD507C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcd45403ecd507c2(regime);
                    bencher.iter(|| rust_dcd45403ecd507c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCD45403ECD507C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcd45403ecd507c2(regime);
                    bencher.iter(|| reference_dcd45403ecd507c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_822E514E02FB687C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_822e514e02fb687c(regime);
                    bencher.iter(|| rust_822e514e02fb687c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_822E514E02FB687C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_822e514e02fb687c(regime);
                    bencher.iter(|| reference_822e514e02fb687c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_2B7CC6C7D9364DF7 , RUST_2B7CC6C7D9364DF7 , REFERENCE_2B7CC6C7D9364DF7 , NATIVE_B8413A668D7ADBD4 , RUST_B8413A668D7ADBD4 , REFERENCE_B8413A668D7ADBD4 , NATIVE_7B88D9E34965EF29 , RUST_7B88D9E34965EF29 , REFERENCE_7B88D9E34965EF29 , NATIVE_C93912257B4986CF , RUST_C93912257B4986CF , REFERENCE_C93912257B4986CF , RUST_9EEA77B104A00F9D , REFERENCE_9EEA77B104A00F9D , RUST_B5E47E6E492056BB , REFERENCE_B5E47E6E492056BB , NATIVE_2E017AC94C47565C , RUST_2E017AC94C47565C , REFERENCE_2E017AC94C47565C , NATIVE_22C7A7205609C349 , RUST_22C7A7205609C349 , REFERENCE_22C7A7205609C349 , NATIVE_0CDB85D962BAA41D , RUST_0CDB85D962BAA41D , REFERENCE_0CDB85D962BAA41D , NATIVE_ADF7CE1DA2473CCA , RUST_ADF7CE1DA2473CCA , REFERENCE_ADF7CE1DA2473CCA , RUST_1131D3AB58F1A1DE , REFERENCE_1131D3AB58F1A1DE , RUST_BFA7C2C8C9883DE0 , REFERENCE_BFA7C2C8C9883DE0 , NATIVE_ACC921CA659BA933 , RUST_ACC921CA659BA933 , REFERENCE_ACC921CA659BA933 , NATIVE_D8F8B5E6E99CC9A9 , RUST_D8F8B5E6E99CC9A9 , REFERENCE_D8F8B5E6E99CC9A9 , NATIVE_DB45CEF1D0794291 , RUST_DB45CEF1D0794291 , REFERENCE_DB45CEF1D0794291 , RUST_F81E81033204369E , REFERENCE_F81E81033204369E , NATIVE_3ED71AFE0B8F3207 , RUST_3ED71AFE0B8F3207 , REFERENCE_3ED71AFE0B8F3207 , RUST_861AE848155522E6 , REFERENCE_861AE848155522E6 , RUST_4F586DC07F5DB51A , REFERENCE_4F586DC07F5DB51A , NATIVE_5110A74CC9DB8B2E , RUST_5110A74CC9DB8B2E , REFERENCE_5110A74CC9DB8B2E , RUST_679E878A1B89ADE4 , REFERENCE_679E878A1B89ADE4 , NATIVE_636645D9CEC51E7C , RUST_636645D9CEC51E7C , REFERENCE_636645D9CEC51E7C , RUST_28121407234CE6F9 , REFERENCE_28121407234CE6F9 , RUST_29201B1657CA4AEF , REFERENCE_29201B1657CA4AEF , RUST_85F62A049D666ABE , REFERENCE_85F62A049D666ABE , RUST_65DEF0F805332247 , REFERENCE_65DEF0F805332247 , RUST_54FB3A78DE4B290A , REFERENCE_54FB3A78DE4B290A , RUST_806AE4331FFAC8C6 , REFERENCE_806AE4331FFAC8C6 , RUST_4A52452FC52C3237 , REFERENCE_4A52452FC52C3237 , RUST_2F99415E5A0676C4 , REFERENCE_2F99415E5A0676C4 , RUST_DCD45403ECD507C2 , REFERENCE_DCD45403ECD507C2 , RUST_822E514E02FB687C , REFERENCE_822E514E02FB687C] , } , } ,);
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
