//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_000";
regexity::regex!(
    Native0,
    "([-+]?(?:(?:3[0-6])|(?:[12]\\d)|[2-9])[rR][0-9A-Za-z]+N?)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "([-+]?(?:(?:3[0-6])|(?:[12]\\d)|[2-9])[rR][0-9A-Za-z]+N?)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(PlayStation (?:Portable|Vita|\\d+))",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(PlayStation (?:Portable|Vita|\\d+))",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(.* may not be NULL|NOT NULL constraint failed: .*)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(.* may not be NULL|NOT NULL constraint failed: .*)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(README.*|CHANGELOG.*|SECURITY.*|meta\\.json|composer\\..*)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(README.*|CHANGELOG.*|SECURITY.*|meta\\.json|composer\\..*)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(with(out)?-\\w+|c\\+\\+11)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(with(out)?-\\w+|c\\+\\+11)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(column(s)? .* (is|are) not unique|UNIQUE constraint failed: .*)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(column(s)? .* (is|are) not unique|UNIQUE constraint failed: .*)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(\\\\.|\\[[^\\]]+\\]|\\*\\*|\\*|\\?|[\\*\\?\\.\\|\\(\\)\\[\\]\\{\\}\\+\\\\\\\\\\^\\$])",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(\\\\.|\\[[^\\]]+\\]|\\*\\*|\\*|\\?|[\\*\\?\\.\\|\\(\\)\\[\\]\\{\\}\\+\\\\\\\\\\^\\$])",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(Android 3\\.\\d|Opera Tablet|Tablet; .{1,100}Firefox/|Android.{0,100}(?:Tab|Pad))",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(Android 3\\.\\d|Opera Tablet|Tablet; .{1,100}Firefox/|Android.{0,100}(?:Tab|Pad))",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "([-.]|\\d+|[^-.\\d]+)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "([-.]|\\d+|[^-.\\d]+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(<|>|!|=|\\sIS NULL|\\sIS NOT NULL|\\sEXISTS|\\sBETWEEN|\\sLIKE|\\sIN\\s*\\(|\\s)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(<|>|!|=|\\sIS NULL|\\sIS NOT NULL|\\sEXISTS|\\sBETWEEN|\\sLIKE|\\sIN\\s*\\(|\\s)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "((?:B|b)rave(?:\\sChrome)?)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "((?:B|b)rave(?:\\sChrome)?)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "([<\\[](?:audio|video)[^>\\]]*[>\\]])\\s*",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "([<\\[](?:audio|video)[^>\\]]*[>\\]])\\s*",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(<a([ \\r\\n\\t]+[^>]+?>|>))<a [^>]+?>([^>]+?)</a></a>",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(<a([ \\r\\n\\t]+[^>]+?>|>))<a [^>]+?>([^>]+?)</a></a>",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(K[Aa][Ii]OS)\\/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(K[Aa][Ii]OS)\\/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(class=[\"'][^'\"]*)align(none|left|right|center)\\s?",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(class=[\"'][^'\"]*)align(none|left|right|center)\\s?",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(Black[Bb]erry)[0-9a-z]+/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(Black[Bb]erry)[0-9a-z]+/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(Black[Bb]erry).{1,200}Version/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(Black[Bb]erry).{1,200}Version/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(Apple\\s?TV)(?:/(\\d+)\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(Apple\\s?TV)(?:/(\\d+)\\.(\\d+)|)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(Barca(?:Pro)?)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(Barca(?:Pro)?)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(Edge?)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(Edge?)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(Pinterest(?:bot|))/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)[;\\s(]+\\+https://www.pinterest.com/bot.html",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(Pinterest(?:bot|))/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)[;\\s(]+\\+https://www.pinterest.com/bot.html",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(Valve(?: Steam|) Client).{1,200}Chrome/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(Valve(?: Steam|) Client).{1,200}Chrome/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(TOUCH(?:TAB|PAD).{1,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(TOUCH(?:TAB|PAD).{1,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "((?:Mac[ +]?|; )OS[ +]X)[\\s+/](?:(\\d+)[_.](\\d+)(?:[_.](\\d+)|)|Mach-O)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "((?:Mac[ +]?|; )OS[ +]X)[\\s+/](?:(\\d+)[_.](\\d+)(?:[_.](\\d+)|)|Mach-O)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "([a-z_]+)\\s*=>\\s*'((?:\\\\'|[^'])*)'",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "([a-z_]+)\\s*=>\\s*'((?:\\\\'|[^'])*)'",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(?P<unit>[\\w]+)\\s+(?P<first>\\d+)-(?P<last>\\d+)\\/(?P<length>\\d+|\\*)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(?P<unit>[\\w]+)\\s+(?P<first>\\d+)-(?P<last>\\d+)\\/(?P<length>\\d+|\\*)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(?P<key>\\w+)\\s*=\\s*(?:(?P<value>[^\",;]*[^\",;\\s])|\"(?P<value2>[^\"]+)\")",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(?P<key>\\w+)\\s*=\\s*(?:(?P<value>[^\",;]*[^\",;\\s])|\"(?P<value2>[^\"]+)\")",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(\\w+)=(?:(?:\")([^\"]+)\"|([^\\s,$]+))",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(\\w+)=(?:(?:\")([^\"]+)\"|([^\\s,$]+))",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(\\w+)=(?:\"([^\"]+)\"|(\\S+))", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(\\w+)=(?:\"([^\"]+)\"|(\\S+))", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "([\\d,]+)(?:Y| year)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "([\\d,]+)(?:Y| year)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "([\\d,]+)(?:d| day)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "([\\d,]+)(?:d| day)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "([\\d,]+)(?:m| minute)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "([\\d,]+)(?:m| minute)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2299usize,
        id: "57469c996b15714e",
        pattern: "([-+]?(?:(?:3[0-6])|(?:[12]\\d)|[2-9])[rR][0-9A-Za-z]+N?)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/BetterThanTomorrow/calva/blob/4c99d3ef0415ed87eba8c657d9da1db153a461f8/clojure.tmLanguage.json",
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
        index: 2095usize,
        id: "cd0770c0dafc6102",
        pattern: "(PlayStation (?:Portable|Vita|\\d+))",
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
        index: 631usize,
        id: "9392e734e5aa7c02",
        pattern: "(.* may not be NULL|NOT NULL constraint failed: .*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/sqlite3_adapter.rb",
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
        index: 2125usize,
        id: "360fcb2513e9c603",
        pattern: "(README.*|CHANGELOG.*|SECURITY.*|meta\\.json|composer\\..*)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/public_html/static.php",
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
        index: 3244usize,
        id: "66cd771ce1c7571a",
        pattern: "(with(out)?-\\w+|c\\+\\+11)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
        index: 3025usize,
        id: "a6eac84a88e8949b",
        pattern: "(column(s)? .* (is|are) not unique|UNIQUE constraint failed: .*)",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/SQLiteConnection.php",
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
        index: 2702usize,
        id: "1ed1a437820a54d2",
        pattern: "(\\\\.|\\[[^\\]]+\\]|\\*\\*|\\*|\\?|[\\*\\?\\.\\|\\(\\)\\[\\]\\{\\}\\+\\\\\\\\\\^\\$])",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/chef_fs/file_pattern.rb",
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
        index: 1818usize,
        id: "b748345b54c1eaa6",
        pattern: "(Android 3\\.\\d|Opera Tablet|Tablet; .{1,100}Firefox/|Android.{0,100}(?:Tab|Pad))",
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
        index: 2308usize,
        id: "5eb21dd0ef9155de",
        pattern: "([-.]|\\d+|[^-.\\d]+)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Version.pm",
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
        index: 818usize,
        id: "bc9160386d838b1b",
        pattern: "(<|>|!|=|\\sIS NULL|\\sIS NOT NULL|\\sEXISTS|\\sBETWEEN|\\sLIKE|\\sIN\\s*\\(|\\s)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/DB_driver.php",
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
        index: 551usize,
        id: "0f52a58d572df85f",
        pattern: "((?:B|b)rave(?:\\sChrome)?)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 2352usize,
        id: "128ceea75e2e703b",
        pattern: "([<\\[](?:audio|video)[^>\\]]*[>\\]])\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 791usize,
        id: "e5cb12e649d7bfc7",
        pattern: "(<a([ \\r\\n\\t]+[^>]+?>|>))<a [^>]+?>([^>]+?)</a></a>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 1999usize,
        id: "53a4f3cf23262764",
        pattern: "(K[Aa][Ii]OS)\\/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3023usize,
        id: "ae47c0b22d7c919f",
        pattern: "(class=[\"'][^'\"]*)align(none|left|right|center)\\s?",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/media.php",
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
        index: 1850usize,
        id: "d2fe1c5367f68ce3",
        pattern: "(Black[Bb]erry)[0-9a-z]+/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 1849usize,
        id: "d5774a6e43e224d9",
        pattern: "(Black[Bb]erry).{1,200}Version/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 1834usize,
        id: "36cfbaadf2fbb3c9",
        pattern: "(Apple\\s?TV)(?:/(\\d+)\\.(\\d+)|)",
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
        index: 1847usize,
        id: "849bd47813d8c2b8",
        pattern: "(Barca(?:Pro)?)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 1927usize,
        id: "824e46840baf9f4f",
        pattern: "(Edge?)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 2092usize,
        id: "7ddd0768fe7d9f70",
        pattern: "(Pinterest(?:bot|))/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)[;\\s(]+\\+https://www.pinterest.com/bot.html",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 2227usize,
        id: "c909f45cb3701163",
        pattern: "(Valve(?: Steam|) Client).{1,200}Chrome/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 2178usize,
        id: "2368a8885f3429c6",
        pattern: "(TOUCH(?:TAB|PAD).{1,200}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 552usize,
        id: "6bf1b099508918d5",
        pattern: "((?:Mac[ +]?|; )OS[ +]X)[\\s+/](?:(\\d+)[_.](\\d+)(?:[_.](\\d+)|)|Mach-O)",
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
        index: 2573usize,
        id: "372987b521c72e28",
        pattern: "([a-z_]+)\\s*=>\\s*'((?:\\\\'|[^'])*)'",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/postgresql/oid/well_known_generator.rb",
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
        index: 1418usize,
        id: "c2bccfcc12ac7b90",
        pattern: "(?P<unit>[\\w]+)\\s+(?P<first>\\d+)-(?P<last>\\d+)\\/(?P<length>\\d+|\\*)",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Http/ResponseEmitter.php",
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
        index: 1398usize,
        id: "1513fb8f71b4d76f",
        pattern: "(?P<key>\\w+)\\s*=\\s*(?:(?P<value>[^\",;]*[^\",;\\s])|\"(?P<value2>[^\"]+)\")",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/web/Request.php",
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
        index: 2856usize,
        id: "42d1e654d5b0138e",
        pattern: "(\\w+)=(?:(?:\")([^\"]+)\"|([^\\s,$]+))",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Http/HeaderUtility.php",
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
        index: 2855usize,
        id: "bce7c7de6d3ad466",
        pattern: "(\\w+)=(?:\"([^\"]+)\"|(\\S+))",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/concerns/liquid_tag_helpers.rb",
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
        index: 2412usize,
        id: "0a32858baef4b5e5",
        pattern: "([\\d,]+)(?:Y| year)",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Report/Entry.pm",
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
        index: 2413usize,
        id: "1b772b82c5f416a5",
        pattern: "([\\d,]+)(?:d| day)",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Report/Entry.pm",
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
        index: 2415usize,
        id: "44010092cf4c687a",
        pattern: "([\\d,]+)(?:m| minute)",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Report/Entry.pm",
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
    fn setup_native_57469c996b15714e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57469C996B15714E,
        GROUP_NAME,
        "count_pcre_3_0_6_12_57469c996b15714e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57469c996b15714e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57469c996b15714e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57469c996b15714e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57469c996b15714e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57469c996b15714e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57469c996b15714e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57469c996b15714e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57469c996b15714e)]
    #[bench::space_run(args = (8usize), setup = setup_native_57469c996b15714e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57469c996b15714e)]
    #[bench::alternating(args = (10usize), setup = setup_native_57469c996b15714e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57469c996b15714e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57469c996b15714e)]
    fn native_57469c996b15714e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57469c996b15714e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57469c996b15714e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57469C996B15714E,
        GROUP_NAME,
        "count_rust_3_0_6_12_57469c996b15714e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57469c996b15714e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57469c996b15714e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57469c996b15714e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57469c996b15714e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57469c996b15714e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57469c996b15714e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57469c996b15714e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57469c996b15714e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57469c996b15714e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57469c996b15714e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57469c996b15714e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57469c996b15714e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57469c996b15714e)]
    fn rust_57469c996b15714e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57469c996b15714e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57469c996b15714e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57469C996B15714E,
        GROUP_NAME,
        "count_rust_3_0_6_12_57469c996b15714e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57469c996b15714e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57469c996b15714e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57469c996b15714e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57469c996b15714e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57469c996b15714e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57469c996b15714e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57469c996b15714e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57469c996b15714e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57469c996b15714e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57469c996b15714e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57469c996b15714e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57469c996b15714e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57469c996b15714e)]
    fn reference_57469c996b15714e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57469c996b15714e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd0770c0dafc6102(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD0770C0DAFC6102,
        GROUP_NAME,
        "count_pcre_playstation_portable_vita_d_cd0770c0dafc6102"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd0770c0dafc6102)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd0770c0dafc6102)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd0770c0dafc6102)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd0770c0dafc6102)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd0770c0dafc6102)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd0770c0dafc6102)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd0770c0dafc6102)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd0770c0dafc6102)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd0770c0dafc6102)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd0770c0dafc6102)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd0770c0dafc6102)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd0770c0dafc6102)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd0770c0dafc6102)]
    fn native_cd0770c0dafc6102(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd0770c0dafc6102"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd0770c0dafc6102(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD0770C0DAFC6102,
        GROUP_NAME,
        "count_rust_playstation_portable_vita_d_cd0770c0dafc6102"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd0770c0dafc6102)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd0770c0dafc6102)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd0770c0dafc6102)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd0770c0dafc6102)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd0770c0dafc6102)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd0770c0dafc6102)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd0770c0dafc6102)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd0770c0dafc6102)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd0770c0dafc6102)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd0770c0dafc6102)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd0770c0dafc6102)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd0770c0dafc6102)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd0770c0dafc6102)]
    fn rust_cd0770c0dafc6102(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd0770c0dafc6102"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd0770c0dafc6102(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD0770C0DAFC6102,
        GROUP_NAME,
        "count_rust_playstation_portable_vita_d_cd0770c0dafc6102"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd0770c0dafc6102)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd0770c0dafc6102)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd0770c0dafc6102)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd0770c0dafc6102)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd0770c0dafc6102)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd0770c0dafc6102)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd0770c0dafc6102)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd0770c0dafc6102)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd0770c0dafc6102)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd0770c0dafc6102)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd0770c0dafc6102)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd0770c0dafc6102)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd0770c0dafc6102)]
    fn reference_cd0770c0dafc6102(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd0770c0dafc6102"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9392e734e5aa7c02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9392E734E5AA7C02,
        GROUP_NAME,
        "count_pcre_may_not_be_null_9392e734e5aa7c02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9392e734e5aa7c02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9392e734e5aa7c02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9392e734e5aa7c02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9392e734e5aa7c02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9392e734e5aa7c02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9392e734e5aa7c02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9392e734e5aa7c02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9392e734e5aa7c02)]
    #[bench::space_run(args = (8usize), setup = setup_native_9392e734e5aa7c02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9392e734e5aa7c02)]
    #[bench::alternating(args = (10usize), setup = setup_native_9392e734e5aa7c02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9392e734e5aa7c02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9392e734e5aa7c02)]
    fn native_9392e734e5aa7c02(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9392e734e5aa7c02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9392e734e5aa7c02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9392E734E5AA7C02,
        GROUP_NAME,
        "count_rust_may_not_be_null_9392e734e5aa7c02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9392e734e5aa7c02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9392e734e5aa7c02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9392e734e5aa7c02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9392e734e5aa7c02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9392e734e5aa7c02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9392e734e5aa7c02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9392e734e5aa7c02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9392e734e5aa7c02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9392e734e5aa7c02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9392e734e5aa7c02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9392e734e5aa7c02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9392e734e5aa7c02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9392e734e5aa7c02)]
    fn rust_9392e734e5aa7c02(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9392e734e5aa7c02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9392e734e5aa7c02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9392E734E5AA7C02,
        GROUP_NAME,
        "count_rust_may_not_be_null_9392e734e5aa7c02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9392e734e5aa7c02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9392e734e5aa7c02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9392e734e5aa7c02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9392e734e5aa7c02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9392e734e5aa7c02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9392e734e5aa7c02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9392e734e5aa7c02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9392e734e5aa7c02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9392e734e5aa7c02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9392e734e5aa7c02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9392e734e5aa7c02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9392e734e5aa7c02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9392e734e5aa7c02)]
    fn reference_9392e734e5aa7c02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9392e734e5aa7c02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_360fcb2513e9c603(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_360FCB2513E9C603,
        GROUP_NAME,
        "count_pcre_readme_changelog_security_me_360fcb2513e9c603"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_360fcb2513e9c603)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_360fcb2513e9c603)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_360fcb2513e9c603)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_360fcb2513e9c603)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_360fcb2513e9c603)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_360fcb2513e9c603)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_360fcb2513e9c603)]
    #[bench::zero_run(args = (7usize), setup = setup_native_360fcb2513e9c603)]
    #[bench::space_run(args = (8usize), setup = setup_native_360fcb2513e9c603)]
    #[bench::newline_run(args = (9usize), setup = setup_native_360fcb2513e9c603)]
    #[bench::alternating(args = (10usize), setup = setup_native_360fcb2513e9c603)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_360fcb2513e9c603)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_360fcb2513e9c603)]
    fn native_360fcb2513e9c603(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_360fcb2513e9c603"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_360fcb2513e9c603(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_360FCB2513E9C603,
        GROUP_NAME,
        "count_rust_readme_changelog_security_me_360fcb2513e9c603"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_360fcb2513e9c603)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_360fcb2513e9c603)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_360fcb2513e9c603)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_360fcb2513e9c603)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_360fcb2513e9c603)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_360fcb2513e9c603)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_360fcb2513e9c603)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_360fcb2513e9c603)]
    #[bench::space_run(args = (8usize), setup = setup_rust_360fcb2513e9c603)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_360fcb2513e9c603)]
    #[bench::alternating(args = (10usize), setup = setup_rust_360fcb2513e9c603)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_360fcb2513e9c603)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_360fcb2513e9c603)]
    fn rust_360fcb2513e9c603(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_360fcb2513e9c603"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_360fcb2513e9c603(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_360FCB2513E9C603,
        GROUP_NAME,
        "count_rust_readme_changelog_security_me_360fcb2513e9c603"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_360fcb2513e9c603)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_360fcb2513e9c603)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_360fcb2513e9c603)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_360fcb2513e9c603)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_360fcb2513e9c603)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_360fcb2513e9c603)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_360fcb2513e9c603)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_360fcb2513e9c603)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_360fcb2513e9c603)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_360fcb2513e9c603)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_360fcb2513e9c603)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_360fcb2513e9c603)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_360fcb2513e9c603)]
    fn reference_360fcb2513e9c603(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_360fcb2513e9c603"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66cd771ce1c7571a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66CD771CE1C7571A,
        GROUP_NAME,
        "count_pcre_with_out_w_c_66cd771ce1c7571a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66cd771ce1c7571a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66cd771ce1c7571a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66cd771ce1c7571a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66cd771ce1c7571a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66cd771ce1c7571a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66cd771ce1c7571a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66cd771ce1c7571a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66cd771ce1c7571a)]
    #[bench::space_run(args = (8usize), setup = setup_native_66cd771ce1c7571a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66cd771ce1c7571a)]
    #[bench::alternating(args = (10usize), setup = setup_native_66cd771ce1c7571a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66cd771ce1c7571a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66cd771ce1c7571a)]
    fn native_66cd771ce1c7571a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66cd771ce1c7571a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66cd771ce1c7571a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66CD771CE1C7571A,
        GROUP_NAME,
        "count_rust_with_out_w_c_66cd771ce1c7571a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66cd771ce1c7571a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66cd771ce1c7571a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66cd771ce1c7571a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66cd771ce1c7571a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66cd771ce1c7571a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66cd771ce1c7571a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66cd771ce1c7571a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66cd771ce1c7571a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66cd771ce1c7571a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66cd771ce1c7571a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66cd771ce1c7571a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66cd771ce1c7571a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66cd771ce1c7571a)]
    fn rust_66cd771ce1c7571a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66cd771ce1c7571a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66cd771ce1c7571a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66CD771CE1C7571A,
        GROUP_NAME,
        "count_rust_with_out_w_c_66cd771ce1c7571a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66cd771ce1c7571a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66cd771ce1c7571a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66cd771ce1c7571a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66cd771ce1c7571a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66cd771ce1c7571a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66cd771ce1c7571a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66cd771ce1c7571a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66cd771ce1c7571a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66cd771ce1c7571a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66cd771ce1c7571a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66cd771ce1c7571a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66cd771ce1c7571a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66cd771ce1c7571a)]
    fn reference_66cd771ce1c7571a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66cd771ce1c7571a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a6eac84a88e8949b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A6EAC84A88E8949B,
        GROUP_NAME,
        "count_pcre_column_s_is_are_a6eac84a88e8949b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a6eac84a88e8949b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a6eac84a88e8949b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a6eac84a88e8949b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a6eac84a88e8949b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a6eac84a88e8949b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a6eac84a88e8949b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a6eac84a88e8949b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a6eac84a88e8949b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a6eac84a88e8949b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a6eac84a88e8949b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a6eac84a88e8949b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a6eac84a88e8949b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a6eac84a88e8949b)]
    fn native_a6eac84a88e8949b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a6eac84a88e8949b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6eac84a88e8949b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6EAC84A88E8949B,
        GROUP_NAME,
        "count_rust_column_s_is_are_a6eac84a88e8949b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6eac84a88e8949b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6eac84a88e8949b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6eac84a88e8949b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6eac84a88e8949b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6eac84a88e8949b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6eac84a88e8949b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6eac84a88e8949b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6eac84a88e8949b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6eac84a88e8949b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6eac84a88e8949b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6eac84a88e8949b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6eac84a88e8949b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6eac84a88e8949b)]
    fn rust_a6eac84a88e8949b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6eac84a88e8949b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6eac84a88e8949b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6EAC84A88E8949B,
        GROUP_NAME,
        "count_rust_column_s_is_are_a6eac84a88e8949b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6eac84a88e8949b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6eac84a88e8949b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6eac84a88e8949b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6eac84a88e8949b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6eac84a88e8949b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6eac84a88e8949b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6eac84a88e8949b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6eac84a88e8949b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6eac84a88e8949b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6eac84a88e8949b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6eac84a88e8949b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6eac84a88e8949b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6eac84a88e8949b)]
    fn reference_a6eac84a88e8949b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6eac84a88e8949b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ed1a437820a54d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1ED1A437820A54D2,
        GROUP_NAME,
        "count_pcre_pattern_1ed1a437820a54d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ed1a437820a54d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ed1a437820a54d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ed1a437820a54d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ed1a437820a54d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ed1a437820a54d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ed1a437820a54d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ed1a437820a54d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ed1a437820a54d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ed1a437820a54d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ed1a437820a54d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ed1a437820a54d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ed1a437820a54d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ed1a437820a54d2)]
    fn native_1ed1a437820a54d2(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ed1a437820a54d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ed1a437820a54d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1ED1A437820A54D2,
        GROUP_NAME,
        "count_rust_pattern_1ed1a437820a54d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ed1a437820a54d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ed1a437820a54d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ed1a437820a54d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ed1a437820a54d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ed1a437820a54d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ed1a437820a54d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ed1a437820a54d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ed1a437820a54d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ed1a437820a54d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ed1a437820a54d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ed1a437820a54d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ed1a437820a54d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ed1a437820a54d2)]
    fn rust_1ed1a437820a54d2(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ed1a437820a54d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ed1a437820a54d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1ED1A437820A54D2,
        GROUP_NAME,
        "count_rust_pattern_1ed1a437820a54d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ed1a437820a54d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ed1a437820a54d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ed1a437820a54d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ed1a437820a54d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ed1a437820a54d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ed1a437820a54d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ed1a437820a54d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ed1a437820a54d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ed1a437820a54d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ed1a437820a54d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ed1a437820a54d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ed1a437820a54d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ed1a437820a54d2)]
    fn reference_1ed1a437820a54d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ed1a437820a54d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b748345b54c1eaa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B748345B54C1EAA6,
        GROUP_NAME,
        "count_pcre_android_3_d_opera_b748345b54c1eaa6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b748345b54c1eaa6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b748345b54c1eaa6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b748345b54c1eaa6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b748345b54c1eaa6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b748345b54c1eaa6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b748345b54c1eaa6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b748345b54c1eaa6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b748345b54c1eaa6)]
    #[bench::space_run(args = (8usize), setup = setup_native_b748345b54c1eaa6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b748345b54c1eaa6)]
    #[bench::alternating(args = (10usize), setup = setup_native_b748345b54c1eaa6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b748345b54c1eaa6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b748345b54c1eaa6)]
    fn native_b748345b54c1eaa6(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b748345b54c1eaa6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b748345b54c1eaa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B748345B54C1EAA6,
        GROUP_NAME,
        "count_rust_android_3_d_opera_b748345b54c1eaa6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b748345b54c1eaa6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b748345b54c1eaa6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b748345b54c1eaa6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b748345b54c1eaa6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b748345b54c1eaa6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b748345b54c1eaa6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b748345b54c1eaa6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b748345b54c1eaa6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b748345b54c1eaa6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b748345b54c1eaa6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b748345b54c1eaa6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b748345b54c1eaa6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b748345b54c1eaa6)]
    fn rust_b748345b54c1eaa6(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b748345b54c1eaa6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b748345b54c1eaa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B748345B54C1EAA6,
        GROUP_NAME,
        "count_rust_android_3_d_opera_b748345b54c1eaa6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b748345b54c1eaa6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b748345b54c1eaa6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b748345b54c1eaa6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b748345b54c1eaa6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b748345b54c1eaa6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b748345b54c1eaa6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b748345b54c1eaa6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b748345b54c1eaa6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b748345b54c1eaa6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b748345b54c1eaa6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b748345b54c1eaa6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b748345b54c1eaa6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b748345b54c1eaa6)]
    fn reference_b748345b54c1eaa6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b748345b54c1eaa6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5eb21dd0ef9155de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5EB21DD0EF9155DE, GROUP_NAME, "count_pcre_d_d_5eb21dd0ef9155de")]
    #[bench::empty(args = (0usize), setup = setup_native_5eb21dd0ef9155de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5eb21dd0ef9155de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5eb21dd0ef9155de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5eb21dd0ef9155de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5eb21dd0ef9155de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5eb21dd0ef9155de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5eb21dd0ef9155de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5eb21dd0ef9155de)]
    #[bench::space_run(args = (8usize), setup = setup_native_5eb21dd0ef9155de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5eb21dd0ef9155de)]
    #[bench::alternating(args = (10usize), setup = setup_native_5eb21dd0ef9155de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5eb21dd0ef9155de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5eb21dd0ef9155de)]
    fn native_5eb21dd0ef9155de(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5eb21dd0ef9155de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5eb21dd0ef9155de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5EB21DD0EF9155DE, GROUP_NAME, "count_rust_d_d_5eb21dd0ef9155de")]
    #[bench::empty(args = (0usize), setup = setup_rust_5eb21dd0ef9155de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5eb21dd0ef9155de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5eb21dd0ef9155de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5eb21dd0ef9155de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5eb21dd0ef9155de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5eb21dd0ef9155de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5eb21dd0ef9155de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5eb21dd0ef9155de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5eb21dd0ef9155de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5eb21dd0ef9155de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5eb21dd0ef9155de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5eb21dd0ef9155de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5eb21dd0ef9155de)]
    fn rust_5eb21dd0ef9155de(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5eb21dd0ef9155de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5eb21dd0ef9155de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EB21DD0EF9155DE,
        GROUP_NAME,
        "count_rust_d_d_5eb21dd0ef9155de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5eb21dd0ef9155de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5eb21dd0ef9155de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5eb21dd0ef9155de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5eb21dd0ef9155de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5eb21dd0ef9155de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5eb21dd0ef9155de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5eb21dd0ef9155de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5eb21dd0ef9155de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5eb21dd0ef9155de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5eb21dd0ef9155de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5eb21dd0ef9155de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5eb21dd0ef9155de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5eb21dd0ef9155de)]
    fn reference_5eb21dd0ef9155de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5eb21dd0ef9155de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc9160386d838b1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC9160386D838B1B,
        GROUP_NAME,
        "count_pcre_sis_null_sis_not_bc9160386d838b1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc9160386d838b1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc9160386d838b1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc9160386d838b1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc9160386d838b1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc9160386d838b1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc9160386d838b1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc9160386d838b1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc9160386d838b1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc9160386d838b1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc9160386d838b1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc9160386d838b1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc9160386d838b1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc9160386d838b1b)]
    fn native_bc9160386d838b1b(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc9160386d838b1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc9160386d838b1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC9160386D838B1B,
        GROUP_NAME,
        "count_rust_sis_null_sis_not_bc9160386d838b1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc9160386d838b1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc9160386d838b1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc9160386d838b1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc9160386d838b1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc9160386d838b1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc9160386d838b1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc9160386d838b1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc9160386d838b1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc9160386d838b1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc9160386d838b1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc9160386d838b1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc9160386d838b1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc9160386d838b1b)]
    fn rust_bc9160386d838b1b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc9160386d838b1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc9160386d838b1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC9160386D838B1B,
        GROUP_NAME,
        "count_rust_sis_null_sis_not_bc9160386d838b1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc9160386d838b1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc9160386d838b1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc9160386d838b1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc9160386d838b1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc9160386d838b1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc9160386d838b1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc9160386d838b1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc9160386d838b1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc9160386d838b1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc9160386d838b1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc9160386d838b1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc9160386d838b1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc9160386d838b1b)]
    fn reference_bc9160386d838b1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc9160386d838b1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f52a58d572df85f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F52A58D572DF85F,
        GROUP_NAME,
        "count_pcre_b_b_rave_schrome_0f52a58d572df85f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f52a58d572df85f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f52a58d572df85f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f52a58d572df85f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f52a58d572df85f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f52a58d572df85f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f52a58d572df85f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f52a58d572df85f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f52a58d572df85f)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f52a58d572df85f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f52a58d572df85f)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f52a58d572df85f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f52a58d572df85f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f52a58d572df85f)]
    fn native_0f52a58d572df85f(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f52a58d572df85f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f52a58d572df85f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F52A58D572DF85F,
        GROUP_NAME,
        "count_rust_b_b_rave_schrome_0f52a58d572df85f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f52a58d572df85f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f52a58d572df85f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f52a58d572df85f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f52a58d572df85f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f52a58d572df85f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f52a58d572df85f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f52a58d572df85f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f52a58d572df85f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f52a58d572df85f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f52a58d572df85f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f52a58d572df85f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f52a58d572df85f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f52a58d572df85f)]
    fn rust_0f52a58d572df85f(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f52a58d572df85f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f52a58d572df85f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F52A58D572DF85F,
        GROUP_NAME,
        "count_rust_b_b_rave_schrome_0f52a58d572df85f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f52a58d572df85f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f52a58d572df85f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f52a58d572df85f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f52a58d572df85f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f52a58d572df85f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f52a58d572df85f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f52a58d572df85f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f52a58d572df85f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f52a58d572df85f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f52a58d572df85f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f52a58d572df85f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f52a58d572df85f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f52a58d572df85f)]
    fn reference_0f52a58d572df85f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f52a58d572df85f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_128ceea75e2e703b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_128CEEA75E2E703B,
        GROUP_NAME,
        "count_pcre_audio_video_s_128ceea75e2e703b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_128ceea75e2e703b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_128ceea75e2e703b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_128ceea75e2e703b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_128ceea75e2e703b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_128ceea75e2e703b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_128ceea75e2e703b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_128ceea75e2e703b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_128ceea75e2e703b)]
    #[bench::space_run(args = (8usize), setup = setup_native_128ceea75e2e703b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_128ceea75e2e703b)]
    #[bench::alternating(args = (10usize), setup = setup_native_128ceea75e2e703b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_128ceea75e2e703b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_128ceea75e2e703b)]
    fn native_128ceea75e2e703b(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_128ceea75e2e703b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_128ceea75e2e703b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_128CEEA75E2E703B,
        GROUP_NAME,
        "count_rust_audio_video_s_128ceea75e2e703b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_128ceea75e2e703b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_128ceea75e2e703b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_128ceea75e2e703b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_128ceea75e2e703b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_128ceea75e2e703b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_128ceea75e2e703b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_128ceea75e2e703b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_128ceea75e2e703b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_128ceea75e2e703b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_128ceea75e2e703b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_128ceea75e2e703b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_128ceea75e2e703b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_128ceea75e2e703b)]
    fn rust_128ceea75e2e703b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_128ceea75e2e703b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_128ceea75e2e703b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_128CEEA75E2E703B,
        GROUP_NAME,
        "count_rust_audio_video_s_128ceea75e2e703b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_128ceea75e2e703b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_128ceea75e2e703b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_128ceea75e2e703b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_128ceea75e2e703b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_128ceea75e2e703b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_128ceea75e2e703b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_128ceea75e2e703b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_128ceea75e2e703b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_128ceea75e2e703b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_128ceea75e2e703b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_128ceea75e2e703b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_128ceea75e2e703b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_128ceea75e2e703b)]
    fn reference_128ceea75e2e703b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_128ceea75e2e703b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5cb12e649d7bfc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5CB12E649D7BFC7,
        GROUP_NAME,
        "count_rust_a_r_n_t_e5cb12e649d7bfc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5cb12e649d7bfc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5cb12e649d7bfc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5cb12e649d7bfc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5cb12e649d7bfc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5cb12e649d7bfc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5cb12e649d7bfc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5cb12e649d7bfc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5cb12e649d7bfc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5cb12e649d7bfc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5cb12e649d7bfc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5cb12e649d7bfc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5cb12e649d7bfc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5cb12e649d7bfc7)]
    fn rust_e5cb12e649d7bfc7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5cb12e649d7bfc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5cb12e649d7bfc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5CB12E649D7BFC7,
        GROUP_NAME,
        "count_rust_a_r_n_t_e5cb12e649d7bfc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5cb12e649d7bfc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5cb12e649d7bfc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5cb12e649d7bfc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5cb12e649d7bfc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5cb12e649d7bfc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5cb12e649d7bfc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5cb12e649d7bfc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5cb12e649d7bfc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5cb12e649d7bfc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5cb12e649d7bfc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5cb12e649d7bfc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5cb12e649d7bfc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5cb12e649d7bfc7)]
    fn reference_e5cb12e649d7bfc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5cb12e649d7bfc7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53a4f3cf23262764(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53A4F3CF23262764,
        GROUP_NAME,
        "count_pcre_k_aa_ii_os_53a4f3cf23262764"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53a4f3cf23262764)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53a4f3cf23262764)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53a4f3cf23262764)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53a4f3cf23262764)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53a4f3cf23262764)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53a4f3cf23262764)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53a4f3cf23262764)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53a4f3cf23262764)]
    #[bench::space_run(args = (8usize), setup = setup_native_53a4f3cf23262764)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53a4f3cf23262764)]
    #[bench::alternating(args = (10usize), setup = setup_native_53a4f3cf23262764)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53a4f3cf23262764)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53a4f3cf23262764)]
    fn native_53a4f3cf23262764(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53a4f3cf23262764"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53a4f3cf23262764(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53A4F3CF23262764,
        GROUP_NAME,
        "count_rust_k_aa_ii_os_53a4f3cf23262764"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53a4f3cf23262764)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53a4f3cf23262764)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53a4f3cf23262764)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53a4f3cf23262764)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53a4f3cf23262764)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53a4f3cf23262764)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53a4f3cf23262764)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53a4f3cf23262764)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53a4f3cf23262764)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53a4f3cf23262764)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53a4f3cf23262764)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53a4f3cf23262764)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53a4f3cf23262764)]
    fn rust_53a4f3cf23262764(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53a4f3cf23262764"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53a4f3cf23262764(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53A4F3CF23262764,
        GROUP_NAME,
        "count_rust_k_aa_ii_os_53a4f3cf23262764"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53a4f3cf23262764)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53a4f3cf23262764)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53a4f3cf23262764)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53a4f3cf23262764)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53a4f3cf23262764)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53a4f3cf23262764)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53a4f3cf23262764)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53a4f3cf23262764)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53a4f3cf23262764)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53a4f3cf23262764)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53a4f3cf23262764)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53a4f3cf23262764)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53a4f3cf23262764)]
    fn reference_53a4f3cf23262764(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53a4f3cf23262764"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae47c0b22d7c919f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE47C0B22D7C919F,
        GROUP_NAME,
        "count_rust_class_align_none_left_ae47c0b22d7c919f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae47c0b22d7c919f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae47c0b22d7c919f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae47c0b22d7c919f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae47c0b22d7c919f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae47c0b22d7c919f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae47c0b22d7c919f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae47c0b22d7c919f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae47c0b22d7c919f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae47c0b22d7c919f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae47c0b22d7c919f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae47c0b22d7c919f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae47c0b22d7c919f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae47c0b22d7c919f)]
    fn rust_ae47c0b22d7c919f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae47c0b22d7c919f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae47c0b22d7c919f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE47C0B22D7C919F,
        GROUP_NAME,
        "count_rust_class_align_none_left_ae47c0b22d7c919f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae47c0b22d7c919f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae47c0b22d7c919f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae47c0b22d7c919f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae47c0b22d7c919f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae47c0b22d7c919f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae47c0b22d7c919f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae47c0b22d7c919f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae47c0b22d7c919f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae47c0b22d7c919f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae47c0b22d7c919f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae47c0b22d7c919f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae47c0b22d7c919f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae47c0b22d7c919f)]
    fn reference_ae47c0b22d7c919f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae47c0b22d7c919f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d2fe1c5367f68ce3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2FE1C5367F68CE3,
        GROUP_NAME,
        "count_pcre_black_bb_erry_0_d2fe1c5367f68ce3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2fe1c5367f68ce3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2fe1c5367f68ce3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2fe1c5367f68ce3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2fe1c5367f68ce3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2fe1c5367f68ce3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2fe1c5367f68ce3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2fe1c5367f68ce3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2fe1c5367f68ce3)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2fe1c5367f68ce3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2fe1c5367f68ce3)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2fe1c5367f68ce3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2fe1c5367f68ce3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2fe1c5367f68ce3)]
    fn native_d2fe1c5367f68ce3(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2fe1c5367f68ce3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2fe1c5367f68ce3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2FE1C5367F68CE3,
        GROUP_NAME,
        "count_rust_black_bb_erry_0_d2fe1c5367f68ce3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2fe1c5367f68ce3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2fe1c5367f68ce3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2fe1c5367f68ce3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2fe1c5367f68ce3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2fe1c5367f68ce3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2fe1c5367f68ce3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2fe1c5367f68ce3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2fe1c5367f68ce3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2fe1c5367f68ce3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2fe1c5367f68ce3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2fe1c5367f68ce3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2fe1c5367f68ce3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2fe1c5367f68ce3)]
    fn rust_d2fe1c5367f68ce3(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2fe1c5367f68ce3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2fe1c5367f68ce3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2FE1C5367F68CE3,
        GROUP_NAME,
        "count_rust_black_bb_erry_0_d2fe1c5367f68ce3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2fe1c5367f68ce3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2fe1c5367f68ce3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2fe1c5367f68ce3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2fe1c5367f68ce3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2fe1c5367f68ce3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2fe1c5367f68ce3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2fe1c5367f68ce3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2fe1c5367f68ce3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2fe1c5367f68ce3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2fe1c5367f68ce3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2fe1c5367f68ce3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2fe1c5367f68ce3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2fe1c5367f68ce3)]
    fn reference_d2fe1c5367f68ce3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2fe1c5367f68ce3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5774a6e43e224d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5774A6E43E224D9,
        GROUP_NAME,
        "count_pcre_black_bb_erry_1_d5774a6e43e224d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5774a6e43e224d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5774a6e43e224d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5774a6e43e224d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5774a6e43e224d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5774a6e43e224d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5774a6e43e224d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5774a6e43e224d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5774a6e43e224d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5774a6e43e224d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5774a6e43e224d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5774a6e43e224d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5774a6e43e224d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5774a6e43e224d9)]
    fn native_d5774a6e43e224d9(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5774a6e43e224d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5774a6e43e224d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5774A6E43E224D9,
        GROUP_NAME,
        "count_rust_black_bb_erry_1_d5774a6e43e224d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5774a6e43e224d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5774a6e43e224d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5774a6e43e224d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5774a6e43e224d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5774a6e43e224d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5774a6e43e224d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5774a6e43e224d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5774a6e43e224d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5774a6e43e224d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5774a6e43e224d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5774a6e43e224d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5774a6e43e224d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5774a6e43e224d9)]
    fn rust_d5774a6e43e224d9(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5774a6e43e224d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5774a6e43e224d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5774A6E43E224D9,
        GROUP_NAME,
        "count_rust_black_bb_erry_1_d5774a6e43e224d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5774a6e43e224d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5774a6e43e224d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5774a6e43e224d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5774a6e43e224d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5774a6e43e224d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5774a6e43e224d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5774a6e43e224d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5774a6e43e224d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5774a6e43e224d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5774a6e43e224d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5774a6e43e224d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5774a6e43e224d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5774a6e43e224d9)]
    fn reference_d5774a6e43e224d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5774a6e43e224d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36cfbaadf2fbb3c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36CFBAADF2FBB3C9,
        GROUP_NAME,
        "count_pcre_apple_s_tv_d_36cfbaadf2fbb3c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36cfbaadf2fbb3c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36cfbaadf2fbb3c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36cfbaadf2fbb3c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36cfbaadf2fbb3c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36cfbaadf2fbb3c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36cfbaadf2fbb3c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36cfbaadf2fbb3c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36cfbaadf2fbb3c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_36cfbaadf2fbb3c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36cfbaadf2fbb3c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_36cfbaadf2fbb3c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36cfbaadf2fbb3c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36cfbaadf2fbb3c9)]
    fn native_36cfbaadf2fbb3c9(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36cfbaadf2fbb3c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36cfbaadf2fbb3c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36CFBAADF2FBB3C9,
        GROUP_NAME,
        "count_rust_apple_s_tv_d_36cfbaadf2fbb3c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36cfbaadf2fbb3c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36cfbaadf2fbb3c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36cfbaadf2fbb3c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36cfbaadf2fbb3c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36cfbaadf2fbb3c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36cfbaadf2fbb3c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36cfbaadf2fbb3c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36cfbaadf2fbb3c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36cfbaadf2fbb3c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36cfbaadf2fbb3c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36cfbaadf2fbb3c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36cfbaadf2fbb3c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36cfbaadf2fbb3c9)]
    fn rust_36cfbaadf2fbb3c9(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36cfbaadf2fbb3c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36cfbaadf2fbb3c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36CFBAADF2FBB3C9,
        GROUP_NAME,
        "count_rust_apple_s_tv_d_36cfbaadf2fbb3c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36cfbaadf2fbb3c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36cfbaadf2fbb3c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36cfbaadf2fbb3c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36cfbaadf2fbb3c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36cfbaadf2fbb3c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36cfbaadf2fbb3c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36cfbaadf2fbb3c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36cfbaadf2fbb3c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36cfbaadf2fbb3c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36cfbaadf2fbb3c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36cfbaadf2fbb3c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36cfbaadf2fbb3c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36cfbaadf2fbb3c9)]
    fn reference_36cfbaadf2fbb3c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36cfbaadf2fbb3c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_849bd47813d8c2b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_849BD47813D8C2B8,
        GROUP_NAME,
        "count_pcre_barca_pro_d_d_849bd47813d8c2b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_849bd47813d8c2b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_849bd47813d8c2b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_849bd47813d8c2b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_849bd47813d8c2b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_849bd47813d8c2b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_849bd47813d8c2b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_849bd47813d8c2b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_849bd47813d8c2b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_849bd47813d8c2b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_849bd47813d8c2b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_849bd47813d8c2b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_849bd47813d8c2b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_849bd47813d8c2b8)]
    fn native_849bd47813d8c2b8(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_849bd47813d8c2b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_849bd47813d8c2b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_849BD47813D8C2B8,
        GROUP_NAME,
        "count_rust_barca_pro_d_d_849bd47813d8c2b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_849bd47813d8c2b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_849bd47813d8c2b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_849bd47813d8c2b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_849bd47813d8c2b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_849bd47813d8c2b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_849bd47813d8c2b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_849bd47813d8c2b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_849bd47813d8c2b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_849bd47813d8c2b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_849bd47813d8c2b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_849bd47813d8c2b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_849bd47813d8c2b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_849bd47813d8c2b8)]
    fn rust_849bd47813d8c2b8(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_849bd47813d8c2b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_849bd47813d8c2b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_849BD47813D8C2B8,
        GROUP_NAME,
        "count_rust_barca_pro_d_d_849bd47813d8c2b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_849bd47813d8c2b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_849bd47813d8c2b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_849bd47813d8c2b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_849bd47813d8c2b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_849bd47813d8c2b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_849bd47813d8c2b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_849bd47813d8c2b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_849bd47813d8c2b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_849bd47813d8c2b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_849bd47813d8c2b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_849bd47813d8c2b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_849bd47813d8c2b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_849bd47813d8c2b8)]
    fn reference_849bd47813d8c2b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_849bd47813d8c2b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_824e46840baf9f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_824E46840BAF9F4F,
        GROUP_NAME,
        "count_pcre_edge_d_d_d_824e46840baf9f4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_824e46840baf9f4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_824e46840baf9f4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_824e46840baf9f4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_824e46840baf9f4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_824e46840baf9f4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_824e46840baf9f4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_824e46840baf9f4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_824e46840baf9f4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_824e46840baf9f4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_824e46840baf9f4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_824e46840baf9f4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_824e46840baf9f4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_824e46840baf9f4f)]
    fn native_824e46840baf9f4f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_824e46840baf9f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_824e46840baf9f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_824E46840BAF9F4F,
        GROUP_NAME,
        "count_rust_edge_d_d_d_824e46840baf9f4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_824e46840baf9f4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_824e46840baf9f4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_824e46840baf9f4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_824e46840baf9f4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_824e46840baf9f4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_824e46840baf9f4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_824e46840baf9f4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_824e46840baf9f4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_824e46840baf9f4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_824e46840baf9f4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_824e46840baf9f4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_824e46840baf9f4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_824e46840baf9f4f)]
    fn rust_824e46840baf9f4f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_824e46840baf9f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_824e46840baf9f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_824E46840BAF9F4F,
        GROUP_NAME,
        "count_rust_edge_d_d_d_824e46840baf9f4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_824e46840baf9f4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_824e46840baf9f4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_824e46840baf9f4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_824e46840baf9f4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_824e46840baf9f4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_824e46840baf9f4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_824e46840baf9f4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_824e46840baf9f4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_824e46840baf9f4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_824e46840baf9f4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_824e46840baf9f4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_824e46840baf9f4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_824e46840baf9f4f)]
    fn reference_824e46840baf9f4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_824e46840baf9f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ddd0768fe7d9f70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7DDD0768FE7D9F70,
        GROUP_NAME,
        "count_pcre_pinterest_bot_d_d_7ddd0768fe7d9f70"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ddd0768fe7d9f70)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ddd0768fe7d9f70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ddd0768fe7d9f70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ddd0768fe7d9f70)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ddd0768fe7d9f70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ddd0768fe7d9f70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ddd0768fe7d9f70)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ddd0768fe7d9f70)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ddd0768fe7d9f70)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ddd0768fe7d9f70)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ddd0768fe7d9f70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ddd0768fe7d9f70)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ddd0768fe7d9f70)]
    fn native_7ddd0768fe7d9f70(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ddd0768fe7d9f70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ddd0768fe7d9f70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DDD0768FE7D9F70,
        GROUP_NAME,
        "count_rust_pinterest_bot_d_d_7ddd0768fe7d9f70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ddd0768fe7d9f70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ddd0768fe7d9f70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ddd0768fe7d9f70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ddd0768fe7d9f70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ddd0768fe7d9f70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ddd0768fe7d9f70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ddd0768fe7d9f70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ddd0768fe7d9f70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ddd0768fe7d9f70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ddd0768fe7d9f70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ddd0768fe7d9f70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ddd0768fe7d9f70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ddd0768fe7d9f70)]
    fn rust_7ddd0768fe7d9f70(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ddd0768fe7d9f70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ddd0768fe7d9f70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DDD0768FE7D9F70,
        GROUP_NAME,
        "count_rust_pinterest_bot_d_d_7ddd0768fe7d9f70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ddd0768fe7d9f70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ddd0768fe7d9f70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ddd0768fe7d9f70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ddd0768fe7d9f70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ddd0768fe7d9f70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ddd0768fe7d9f70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ddd0768fe7d9f70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ddd0768fe7d9f70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ddd0768fe7d9f70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ddd0768fe7d9f70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ddd0768fe7d9f70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ddd0768fe7d9f70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ddd0768fe7d9f70)]
    fn reference_7ddd0768fe7d9f70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ddd0768fe7d9f70"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c909f45cb3701163(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C909F45CB3701163,
        GROUP_NAME,
        "count_pcre_valve_steam_client_1_c909f45cb3701163"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c909f45cb3701163)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c909f45cb3701163)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c909f45cb3701163)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c909f45cb3701163)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c909f45cb3701163)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c909f45cb3701163)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c909f45cb3701163)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c909f45cb3701163)]
    #[bench::space_run(args = (8usize), setup = setup_native_c909f45cb3701163)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c909f45cb3701163)]
    #[bench::alternating(args = (10usize), setup = setup_native_c909f45cb3701163)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c909f45cb3701163)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c909f45cb3701163)]
    fn native_c909f45cb3701163(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c909f45cb3701163"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c909f45cb3701163(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C909F45CB3701163,
        GROUP_NAME,
        "count_rust_valve_steam_client_1_c909f45cb3701163"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c909f45cb3701163)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c909f45cb3701163)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c909f45cb3701163)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c909f45cb3701163)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c909f45cb3701163)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c909f45cb3701163)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c909f45cb3701163)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c909f45cb3701163)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c909f45cb3701163)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c909f45cb3701163)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c909f45cb3701163)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c909f45cb3701163)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c909f45cb3701163)]
    fn rust_c909f45cb3701163(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c909f45cb3701163"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c909f45cb3701163(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C909F45CB3701163,
        GROUP_NAME,
        "count_rust_valve_steam_client_1_c909f45cb3701163"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c909f45cb3701163)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c909f45cb3701163)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c909f45cb3701163)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c909f45cb3701163)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c909f45cb3701163)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c909f45cb3701163)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c909f45cb3701163)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c909f45cb3701163)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c909f45cb3701163)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c909f45cb3701163)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c909f45cb3701163)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c909f45cb3701163)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c909f45cb3701163)]
    fn reference_c909f45cb3701163(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c909f45cb3701163"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2368a8885f3429c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2368A8885F3429C6,
        GROUP_NAME,
        "count_pcre_touch_tab_pad_1_2368a8885f3429c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2368a8885f3429c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2368a8885f3429c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2368a8885f3429c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2368a8885f3429c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2368a8885f3429c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2368a8885f3429c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2368a8885f3429c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2368a8885f3429c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_2368a8885f3429c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2368a8885f3429c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_2368a8885f3429c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2368a8885f3429c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2368a8885f3429c6)]
    fn native_2368a8885f3429c6(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2368a8885f3429c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2368a8885f3429c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2368A8885F3429C6,
        GROUP_NAME,
        "count_rust_touch_tab_pad_1_2368a8885f3429c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2368a8885f3429c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2368a8885f3429c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2368a8885f3429c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2368a8885f3429c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2368a8885f3429c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2368a8885f3429c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2368a8885f3429c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2368a8885f3429c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2368a8885f3429c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2368a8885f3429c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2368a8885f3429c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2368a8885f3429c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2368a8885f3429c6)]
    fn rust_2368a8885f3429c6(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2368a8885f3429c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2368a8885f3429c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2368A8885F3429C6,
        GROUP_NAME,
        "count_rust_touch_tab_pad_1_2368a8885f3429c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2368a8885f3429c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2368a8885f3429c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2368a8885f3429c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2368a8885f3429c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2368a8885f3429c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2368a8885f3429c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2368a8885f3429c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2368a8885f3429c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2368a8885f3429c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2368a8885f3429c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2368a8885f3429c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2368a8885f3429c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2368a8885f3429c6)]
    fn reference_2368a8885f3429c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2368a8885f3429c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6bf1b099508918d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BF1B099508918D5,
        GROUP_NAME,
        "count_pcre_mac_os_x_s_6bf1b099508918d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6bf1b099508918d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6bf1b099508918d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6bf1b099508918d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6bf1b099508918d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6bf1b099508918d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6bf1b099508918d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6bf1b099508918d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6bf1b099508918d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_6bf1b099508918d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6bf1b099508918d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_6bf1b099508918d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6bf1b099508918d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6bf1b099508918d5)]
    fn native_6bf1b099508918d5(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6bf1b099508918d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bf1b099508918d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BF1B099508918D5,
        GROUP_NAME,
        "count_rust_mac_os_x_s_6bf1b099508918d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bf1b099508918d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bf1b099508918d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bf1b099508918d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bf1b099508918d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bf1b099508918d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bf1b099508918d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bf1b099508918d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bf1b099508918d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bf1b099508918d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bf1b099508918d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bf1b099508918d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bf1b099508918d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bf1b099508918d5)]
    fn rust_6bf1b099508918d5(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bf1b099508918d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bf1b099508918d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BF1B099508918D5,
        GROUP_NAME,
        "count_rust_mac_os_x_s_6bf1b099508918d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bf1b099508918d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bf1b099508918d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bf1b099508918d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bf1b099508918d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bf1b099508918d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bf1b099508918d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bf1b099508918d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bf1b099508918d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bf1b099508918d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bf1b099508918d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bf1b099508918d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bf1b099508918d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bf1b099508918d5)]
    fn reference_6bf1b099508918d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bf1b099508918d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_372987b521c72e28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_372987B521C72E28,
        GROUP_NAME,
        "count_pcre_a_z_s_s_372987b521c72e28"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_372987b521c72e28)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_372987b521c72e28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_372987b521c72e28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_372987b521c72e28)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_372987b521c72e28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_372987b521c72e28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_372987b521c72e28)]
    #[bench::zero_run(args = (7usize), setup = setup_native_372987b521c72e28)]
    #[bench::space_run(args = (8usize), setup = setup_native_372987b521c72e28)]
    #[bench::newline_run(args = (9usize), setup = setup_native_372987b521c72e28)]
    #[bench::alternating(args = (10usize), setup = setup_native_372987b521c72e28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_372987b521c72e28)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_372987b521c72e28)]
    fn native_372987b521c72e28(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_372987b521c72e28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_372987b521c72e28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_372987B521C72E28,
        GROUP_NAME,
        "count_rust_a_z_s_s_372987b521c72e28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_372987b521c72e28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_372987b521c72e28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_372987b521c72e28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_372987b521c72e28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_372987b521c72e28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_372987b521c72e28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_372987b521c72e28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_372987b521c72e28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_372987b521c72e28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_372987b521c72e28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_372987b521c72e28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_372987b521c72e28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_372987b521c72e28)]
    fn rust_372987b521c72e28(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_372987b521c72e28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_372987b521c72e28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_372987B521C72E28,
        GROUP_NAME,
        "count_rust_a_z_s_s_372987b521c72e28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_372987b521c72e28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_372987b521c72e28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_372987b521c72e28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_372987b521c72e28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_372987b521c72e28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_372987b521c72e28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_372987b521c72e28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_372987b521c72e28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_372987b521c72e28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_372987b521c72e28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_372987b521c72e28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_372987b521c72e28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_372987b521c72e28)]
    fn reference_372987b521c72e28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_372987b521c72e28"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c2bccfcc12ac7b90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C2BCCFCC12AC7B90,
        GROUP_NAME,
        "count_pcre_p_unit_w_s_c2bccfcc12ac7b90"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c2bccfcc12ac7b90)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c2bccfcc12ac7b90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c2bccfcc12ac7b90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c2bccfcc12ac7b90)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c2bccfcc12ac7b90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c2bccfcc12ac7b90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c2bccfcc12ac7b90)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c2bccfcc12ac7b90)]
    #[bench::space_run(args = (8usize), setup = setup_native_c2bccfcc12ac7b90)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c2bccfcc12ac7b90)]
    #[bench::alternating(args = (10usize), setup = setup_native_c2bccfcc12ac7b90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c2bccfcc12ac7b90)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c2bccfcc12ac7b90)]
    fn native_c2bccfcc12ac7b90(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c2bccfcc12ac7b90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2bccfcc12ac7b90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2BCCFCC12AC7B90,
        GROUP_NAME,
        "count_rust_p_unit_w_s_c2bccfcc12ac7b90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2bccfcc12ac7b90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2bccfcc12ac7b90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2bccfcc12ac7b90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2bccfcc12ac7b90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2bccfcc12ac7b90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2bccfcc12ac7b90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2bccfcc12ac7b90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2bccfcc12ac7b90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2bccfcc12ac7b90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2bccfcc12ac7b90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2bccfcc12ac7b90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2bccfcc12ac7b90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2bccfcc12ac7b90)]
    fn rust_c2bccfcc12ac7b90(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2bccfcc12ac7b90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2bccfcc12ac7b90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2BCCFCC12AC7B90,
        GROUP_NAME,
        "count_rust_p_unit_w_s_c2bccfcc12ac7b90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2bccfcc12ac7b90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2bccfcc12ac7b90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2bccfcc12ac7b90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2bccfcc12ac7b90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2bccfcc12ac7b90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2bccfcc12ac7b90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2bccfcc12ac7b90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2bccfcc12ac7b90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2bccfcc12ac7b90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2bccfcc12ac7b90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2bccfcc12ac7b90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2bccfcc12ac7b90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2bccfcc12ac7b90)]
    fn reference_c2bccfcc12ac7b90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2bccfcc12ac7b90"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1513fb8f71b4d76f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1513FB8F71B4D76F,
        GROUP_NAME,
        "count_pcre_p_key_w_s_1513fb8f71b4d76f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1513fb8f71b4d76f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1513fb8f71b4d76f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1513fb8f71b4d76f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1513fb8f71b4d76f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1513fb8f71b4d76f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1513fb8f71b4d76f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1513fb8f71b4d76f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1513fb8f71b4d76f)]
    #[bench::space_run(args = (8usize), setup = setup_native_1513fb8f71b4d76f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1513fb8f71b4d76f)]
    #[bench::alternating(args = (10usize), setup = setup_native_1513fb8f71b4d76f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1513fb8f71b4d76f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1513fb8f71b4d76f)]
    fn native_1513fb8f71b4d76f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1513fb8f71b4d76f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1513fb8f71b4d76f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1513FB8F71B4D76F,
        GROUP_NAME,
        "count_rust_p_key_w_s_1513fb8f71b4d76f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1513fb8f71b4d76f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1513fb8f71b4d76f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1513fb8f71b4d76f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1513fb8f71b4d76f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1513fb8f71b4d76f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1513fb8f71b4d76f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1513fb8f71b4d76f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1513fb8f71b4d76f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1513fb8f71b4d76f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1513fb8f71b4d76f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1513fb8f71b4d76f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1513fb8f71b4d76f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1513fb8f71b4d76f)]
    fn rust_1513fb8f71b4d76f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1513fb8f71b4d76f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1513fb8f71b4d76f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1513FB8F71B4D76F,
        GROUP_NAME,
        "count_rust_p_key_w_s_1513fb8f71b4d76f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1513fb8f71b4d76f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1513fb8f71b4d76f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1513fb8f71b4d76f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1513fb8f71b4d76f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1513fb8f71b4d76f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1513fb8f71b4d76f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1513fb8f71b4d76f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1513fb8f71b4d76f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1513fb8f71b4d76f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1513fb8f71b4d76f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1513fb8f71b4d76f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1513fb8f71b4d76f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1513fb8f71b4d76f)]
    fn reference_1513fb8f71b4d76f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1513fb8f71b4d76f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_42d1e654d5b0138e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_42D1E654D5B0138E, GROUP_NAME, "count_pcre_w_s_42d1e654d5b0138e")]
    #[bench::empty(args = (0usize), setup = setup_native_42d1e654d5b0138e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42d1e654d5b0138e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42d1e654d5b0138e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42d1e654d5b0138e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42d1e654d5b0138e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42d1e654d5b0138e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42d1e654d5b0138e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42d1e654d5b0138e)]
    #[bench::space_run(args = (8usize), setup = setup_native_42d1e654d5b0138e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42d1e654d5b0138e)]
    #[bench::alternating(args = (10usize), setup = setup_native_42d1e654d5b0138e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42d1e654d5b0138e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42d1e654d5b0138e)]
    fn native_42d1e654d5b0138e(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42d1e654d5b0138e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42d1e654d5b0138e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_42D1E654D5B0138E, GROUP_NAME, "count_rust_w_s_42d1e654d5b0138e")]
    #[bench::empty(args = (0usize), setup = setup_rust_42d1e654d5b0138e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42d1e654d5b0138e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42d1e654d5b0138e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42d1e654d5b0138e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42d1e654d5b0138e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42d1e654d5b0138e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42d1e654d5b0138e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42d1e654d5b0138e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42d1e654d5b0138e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42d1e654d5b0138e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42d1e654d5b0138e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42d1e654d5b0138e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42d1e654d5b0138e)]
    fn rust_42d1e654d5b0138e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42d1e654d5b0138e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42d1e654d5b0138e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42D1E654D5B0138E,
        GROUP_NAME,
        "count_rust_w_s_42d1e654d5b0138e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42d1e654d5b0138e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42d1e654d5b0138e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42d1e654d5b0138e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42d1e654d5b0138e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42d1e654d5b0138e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42d1e654d5b0138e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42d1e654d5b0138e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42d1e654d5b0138e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42d1e654d5b0138e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42d1e654d5b0138e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42d1e654d5b0138e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42d1e654d5b0138e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42d1e654d5b0138e)]
    fn reference_42d1e654d5b0138e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42d1e654d5b0138e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bce7c7de6d3ad466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_BCE7C7DE6D3AD466, GROUP_NAME, "count_pcre_w_s_bce7c7de6d3ad466")]
    #[bench::empty(args = (0usize), setup = setup_native_bce7c7de6d3ad466)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bce7c7de6d3ad466)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bce7c7de6d3ad466)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bce7c7de6d3ad466)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bce7c7de6d3ad466)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bce7c7de6d3ad466)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bce7c7de6d3ad466)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bce7c7de6d3ad466)]
    #[bench::space_run(args = (8usize), setup = setup_native_bce7c7de6d3ad466)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bce7c7de6d3ad466)]
    #[bench::alternating(args = (10usize), setup = setup_native_bce7c7de6d3ad466)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bce7c7de6d3ad466)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bce7c7de6d3ad466)]
    fn native_bce7c7de6d3ad466(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bce7c7de6d3ad466"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bce7c7de6d3ad466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BCE7C7DE6D3AD466, GROUP_NAME, "count_rust_w_s_bce7c7de6d3ad466")]
    #[bench::empty(args = (0usize), setup = setup_rust_bce7c7de6d3ad466)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bce7c7de6d3ad466)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bce7c7de6d3ad466)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bce7c7de6d3ad466)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bce7c7de6d3ad466)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bce7c7de6d3ad466)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bce7c7de6d3ad466)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bce7c7de6d3ad466)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bce7c7de6d3ad466)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bce7c7de6d3ad466)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bce7c7de6d3ad466)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bce7c7de6d3ad466)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bce7c7de6d3ad466)]
    fn rust_bce7c7de6d3ad466(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bce7c7de6d3ad466"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bce7c7de6d3ad466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCE7C7DE6D3AD466,
        GROUP_NAME,
        "count_rust_w_s_bce7c7de6d3ad466"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bce7c7de6d3ad466)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bce7c7de6d3ad466)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bce7c7de6d3ad466)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bce7c7de6d3ad466)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bce7c7de6d3ad466)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bce7c7de6d3ad466)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bce7c7de6d3ad466)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bce7c7de6d3ad466)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bce7c7de6d3ad466)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bce7c7de6d3ad466)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bce7c7de6d3ad466)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bce7c7de6d3ad466)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bce7c7de6d3ad466)]
    fn reference_bce7c7de6d3ad466(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bce7c7de6d3ad466"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a32858baef4b5e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A32858BAEF4B5E5,
        GROUP_NAME,
        "count_pcre_d_y_year_0a32858baef4b5e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a32858baef4b5e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a32858baef4b5e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a32858baef4b5e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a32858baef4b5e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a32858baef4b5e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a32858baef4b5e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a32858baef4b5e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a32858baef4b5e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a32858baef4b5e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a32858baef4b5e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a32858baef4b5e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a32858baef4b5e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a32858baef4b5e5)]
    fn native_0a32858baef4b5e5(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a32858baef4b5e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a32858baef4b5e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A32858BAEF4B5E5,
        GROUP_NAME,
        "count_rust_d_y_year_0a32858baef4b5e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a32858baef4b5e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a32858baef4b5e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a32858baef4b5e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a32858baef4b5e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a32858baef4b5e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a32858baef4b5e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a32858baef4b5e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a32858baef4b5e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a32858baef4b5e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a32858baef4b5e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a32858baef4b5e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a32858baef4b5e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a32858baef4b5e5)]
    fn rust_0a32858baef4b5e5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a32858baef4b5e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a32858baef4b5e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A32858BAEF4B5E5,
        GROUP_NAME,
        "count_rust_d_y_year_0a32858baef4b5e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a32858baef4b5e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a32858baef4b5e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a32858baef4b5e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a32858baef4b5e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a32858baef4b5e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a32858baef4b5e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a32858baef4b5e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a32858baef4b5e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a32858baef4b5e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a32858baef4b5e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a32858baef4b5e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a32858baef4b5e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a32858baef4b5e5)]
    fn reference_0a32858baef4b5e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a32858baef4b5e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b772b82c5f416a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B772B82C5F416A5,
        GROUP_NAME,
        "count_pcre_d_d_day_1b772b82c5f416a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b772b82c5f416a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b772b82c5f416a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b772b82c5f416a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b772b82c5f416a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b772b82c5f416a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b772b82c5f416a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b772b82c5f416a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b772b82c5f416a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b772b82c5f416a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b772b82c5f416a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b772b82c5f416a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b772b82c5f416a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b772b82c5f416a5)]
    fn native_1b772b82c5f416a5(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b772b82c5f416a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b772b82c5f416a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B772B82C5F416A5,
        GROUP_NAME,
        "count_rust_d_d_day_1b772b82c5f416a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b772b82c5f416a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b772b82c5f416a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b772b82c5f416a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b772b82c5f416a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b772b82c5f416a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b772b82c5f416a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b772b82c5f416a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b772b82c5f416a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b772b82c5f416a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b772b82c5f416a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b772b82c5f416a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b772b82c5f416a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b772b82c5f416a5)]
    fn rust_1b772b82c5f416a5(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b772b82c5f416a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b772b82c5f416a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B772B82C5F416A5,
        GROUP_NAME,
        "count_rust_d_d_day_1b772b82c5f416a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b772b82c5f416a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b772b82c5f416a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b772b82c5f416a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b772b82c5f416a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b772b82c5f416a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b772b82c5f416a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b772b82c5f416a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b772b82c5f416a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b772b82c5f416a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b772b82c5f416a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b772b82c5f416a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b772b82c5f416a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b772b82c5f416a5)]
    fn reference_1b772b82c5f416a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b772b82c5f416a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44010092cf4c687a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44010092CF4C687A,
        GROUP_NAME,
        "count_pcre_d_m_minute_44010092cf4c687a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44010092cf4c687a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44010092cf4c687a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44010092cf4c687a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44010092cf4c687a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44010092cf4c687a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44010092cf4c687a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44010092cf4c687a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44010092cf4c687a)]
    #[bench::space_run(args = (8usize), setup = setup_native_44010092cf4c687a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44010092cf4c687a)]
    #[bench::alternating(args = (10usize), setup = setup_native_44010092cf4c687a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44010092cf4c687a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44010092cf4c687a)]
    fn native_44010092cf4c687a(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44010092cf4c687a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44010092cf4c687a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44010092CF4C687A,
        GROUP_NAME,
        "count_rust_d_m_minute_44010092cf4c687a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44010092cf4c687a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44010092cf4c687a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44010092cf4c687a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44010092cf4c687a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44010092cf4c687a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44010092cf4c687a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44010092cf4c687a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44010092cf4c687a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44010092cf4c687a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44010092cf4c687a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44010092cf4c687a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44010092cf4c687a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44010092cf4c687a)]
    fn rust_44010092cf4c687a(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44010092cf4c687a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44010092cf4c687a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44010092CF4C687A,
        GROUP_NAME,
        "count_rust_d_m_minute_44010092cf4c687a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44010092cf4c687a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44010092cf4c687a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44010092cf4c687a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44010092cf4c687a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44010092cf4c687a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44010092cf4c687a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44010092cf4c687a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44010092cf4c687a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44010092cf4c687a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44010092cf4c687a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44010092cf4c687a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44010092cf4c687a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44010092cf4c687a)]
    fn reference_44010092cf4c687a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44010092cf4c687a"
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
                criterion::BenchmarkId::new(NATIVE_57469C996B15714E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57469c996b15714e(regime);
                    bencher.iter(|| native_57469c996b15714e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57469C996B15714E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57469c996b15714e(regime);
                    bencher.iter(|| rust_57469c996b15714e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57469C996B15714E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57469c996b15714e(regime);
                    bencher.iter(|| reference_57469c996b15714e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD0770C0DAFC6102.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd0770c0dafc6102(regime);
                    bencher.iter(|| native_cd0770c0dafc6102(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD0770C0DAFC6102.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd0770c0dafc6102(regime);
                    bencher.iter(|| rust_cd0770c0dafc6102(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD0770C0DAFC6102.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd0770c0dafc6102(regime);
                    bencher.iter(|| reference_cd0770c0dafc6102(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9392E734E5AA7C02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9392e734e5aa7c02(regime);
                    bencher.iter(|| native_9392e734e5aa7c02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9392E734E5AA7C02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9392e734e5aa7c02(regime);
                    bencher.iter(|| rust_9392e734e5aa7c02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9392E734E5AA7C02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9392e734e5aa7c02(regime);
                    bencher.iter(|| reference_9392e734e5aa7c02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_360FCB2513E9C603.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_360fcb2513e9c603(regime);
                    bencher.iter(|| native_360fcb2513e9c603(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_360FCB2513E9C603.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_360fcb2513e9c603(regime);
                    bencher.iter(|| rust_360fcb2513e9c603(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_360FCB2513E9C603.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_360fcb2513e9c603(regime);
                    bencher.iter(|| reference_360fcb2513e9c603(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66CD771CE1C7571A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66cd771ce1c7571a(regime);
                    bencher.iter(|| native_66cd771ce1c7571a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66CD771CE1C7571A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66cd771ce1c7571a(regime);
                    bencher.iter(|| rust_66cd771ce1c7571a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66CD771CE1C7571A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66cd771ce1c7571a(regime);
                    bencher.iter(|| reference_66cd771ce1c7571a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A6EAC84A88E8949B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a6eac84a88e8949b(regime);
                    bencher.iter(|| native_a6eac84a88e8949b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6EAC84A88E8949B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6eac84a88e8949b(regime);
                    bencher.iter(|| rust_a6eac84a88e8949b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6EAC84A88E8949B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6eac84a88e8949b(regime);
                    bencher.iter(|| reference_a6eac84a88e8949b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1ED1A437820A54D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ed1a437820a54d2(regime);
                    bencher.iter(|| native_1ed1a437820a54d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1ED1A437820A54D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ed1a437820a54d2(regime);
                    bencher.iter(|| rust_1ed1a437820a54d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1ED1A437820A54D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ed1a437820a54d2(regime);
                    bencher.iter(|| reference_1ed1a437820a54d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B748345B54C1EAA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b748345b54c1eaa6(regime);
                    bencher.iter(|| native_b748345b54c1eaa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B748345B54C1EAA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b748345b54c1eaa6(regime);
                    bencher.iter(|| rust_b748345b54c1eaa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B748345B54C1EAA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b748345b54c1eaa6(regime);
                    bencher.iter(|| reference_b748345b54c1eaa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5EB21DD0EF9155DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5eb21dd0ef9155de(regime);
                    bencher.iter(|| native_5eb21dd0ef9155de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EB21DD0EF9155DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5eb21dd0ef9155de(regime);
                    bencher.iter(|| rust_5eb21dd0ef9155de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EB21DD0EF9155DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5eb21dd0ef9155de(regime);
                    bencher.iter(|| reference_5eb21dd0ef9155de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC9160386D838B1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc9160386d838b1b(regime);
                    bencher.iter(|| native_bc9160386d838b1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC9160386D838B1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc9160386d838b1b(regime);
                    bencher.iter(|| rust_bc9160386d838b1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC9160386D838B1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc9160386d838b1b(regime);
                    bencher.iter(|| reference_bc9160386d838b1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F52A58D572DF85F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f52a58d572df85f(regime);
                    bencher.iter(|| native_0f52a58d572df85f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F52A58D572DF85F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f52a58d572df85f(regime);
                    bencher.iter(|| rust_0f52a58d572df85f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F52A58D572DF85F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f52a58d572df85f(regime);
                    bencher.iter(|| reference_0f52a58d572df85f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_128CEEA75E2E703B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_128ceea75e2e703b(regime);
                    bencher.iter(|| native_128ceea75e2e703b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_128CEEA75E2E703B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_128ceea75e2e703b(regime);
                    bencher.iter(|| rust_128ceea75e2e703b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_128CEEA75E2E703B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_128ceea75e2e703b(regime);
                    bencher.iter(|| reference_128ceea75e2e703b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5CB12E649D7BFC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5cb12e649d7bfc7(regime);
                    bencher.iter(|| rust_e5cb12e649d7bfc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5CB12E649D7BFC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5cb12e649d7bfc7(regime);
                    bencher.iter(|| reference_e5cb12e649d7bfc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53A4F3CF23262764.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53a4f3cf23262764(regime);
                    bencher.iter(|| native_53a4f3cf23262764(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53A4F3CF23262764.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53a4f3cf23262764(regime);
                    bencher.iter(|| rust_53a4f3cf23262764(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53A4F3CF23262764.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53a4f3cf23262764(regime);
                    bencher.iter(|| reference_53a4f3cf23262764(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE47C0B22D7C919F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae47c0b22d7c919f(regime);
                    bencher.iter(|| rust_ae47c0b22d7c919f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE47C0B22D7C919F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae47c0b22d7c919f(regime);
                    bencher.iter(|| reference_ae47c0b22d7c919f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D2FE1C5367F68CE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2fe1c5367f68ce3(regime);
                    bencher.iter(|| native_d2fe1c5367f68ce3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2FE1C5367F68CE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2fe1c5367f68ce3(regime);
                    bencher.iter(|| rust_d2fe1c5367f68ce3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2FE1C5367F68CE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2fe1c5367f68ce3(regime);
                    bencher.iter(|| reference_d2fe1c5367f68ce3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5774A6E43E224D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5774a6e43e224d9(regime);
                    bencher.iter(|| native_d5774a6e43e224d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5774A6E43E224D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5774a6e43e224d9(regime);
                    bencher.iter(|| rust_d5774a6e43e224d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5774A6E43E224D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5774a6e43e224d9(regime);
                    bencher.iter(|| reference_d5774a6e43e224d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36CFBAADF2FBB3C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36cfbaadf2fbb3c9(regime);
                    bencher.iter(|| native_36cfbaadf2fbb3c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36CFBAADF2FBB3C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36cfbaadf2fbb3c9(regime);
                    bencher.iter(|| rust_36cfbaadf2fbb3c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36CFBAADF2FBB3C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36cfbaadf2fbb3c9(regime);
                    bencher.iter(|| reference_36cfbaadf2fbb3c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_849BD47813D8C2B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_849bd47813d8c2b8(regime);
                    bencher.iter(|| native_849bd47813d8c2b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_849BD47813D8C2B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_849bd47813d8c2b8(regime);
                    bencher.iter(|| rust_849bd47813d8c2b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_849BD47813D8C2B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_849bd47813d8c2b8(regime);
                    bencher.iter(|| reference_849bd47813d8c2b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_824E46840BAF9F4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_824e46840baf9f4f(regime);
                    bencher.iter(|| native_824e46840baf9f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_824E46840BAF9F4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_824e46840baf9f4f(regime);
                    bencher.iter(|| rust_824e46840baf9f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_824E46840BAF9F4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_824e46840baf9f4f(regime);
                    bencher.iter(|| reference_824e46840baf9f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7DDD0768FE7D9F70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ddd0768fe7d9f70(regime);
                    bencher.iter(|| native_7ddd0768fe7d9f70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DDD0768FE7D9F70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ddd0768fe7d9f70(regime);
                    bencher.iter(|| rust_7ddd0768fe7d9f70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DDD0768FE7D9F70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ddd0768fe7d9f70(regime);
                    bencher.iter(|| reference_7ddd0768fe7d9f70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C909F45CB3701163.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c909f45cb3701163(regime);
                    bencher.iter(|| native_c909f45cb3701163(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C909F45CB3701163.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c909f45cb3701163(regime);
                    bencher.iter(|| rust_c909f45cb3701163(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C909F45CB3701163.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c909f45cb3701163(regime);
                    bencher.iter(|| reference_c909f45cb3701163(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2368A8885F3429C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2368a8885f3429c6(regime);
                    bencher.iter(|| native_2368a8885f3429c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2368A8885F3429C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2368a8885f3429c6(regime);
                    bencher.iter(|| rust_2368a8885f3429c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2368A8885F3429C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2368a8885f3429c6(regime);
                    bencher.iter(|| reference_2368a8885f3429c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BF1B099508918D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6bf1b099508918d5(regime);
                    bencher.iter(|| native_6bf1b099508918d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BF1B099508918D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bf1b099508918d5(regime);
                    bencher.iter(|| rust_6bf1b099508918d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BF1B099508918D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bf1b099508918d5(regime);
                    bencher.iter(|| reference_6bf1b099508918d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_372987B521C72E28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_372987b521c72e28(regime);
                    bencher.iter(|| native_372987b521c72e28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_372987B521C72E28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_372987b521c72e28(regime);
                    bencher.iter(|| rust_372987b521c72e28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_372987B521C72E28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_372987b521c72e28(regime);
                    bencher.iter(|| reference_372987b521c72e28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C2BCCFCC12AC7B90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c2bccfcc12ac7b90(regime);
                    bencher.iter(|| native_c2bccfcc12ac7b90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2BCCFCC12AC7B90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2bccfcc12ac7b90(regime);
                    bencher.iter(|| rust_c2bccfcc12ac7b90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2BCCFCC12AC7B90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2bccfcc12ac7b90(regime);
                    bencher.iter(|| reference_c2bccfcc12ac7b90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1513FB8F71B4D76F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1513fb8f71b4d76f(regime);
                    bencher.iter(|| native_1513fb8f71b4d76f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1513FB8F71B4D76F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1513fb8f71b4d76f(regime);
                    bencher.iter(|| rust_1513fb8f71b4d76f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1513FB8F71B4D76F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1513fb8f71b4d76f(regime);
                    bencher.iter(|| reference_1513fb8f71b4d76f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_42D1E654D5B0138E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42d1e654d5b0138e(regime);
                    bencher.iter(|| native_42d1e654d5b0138e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42D1E654D5B0138E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42d1e654d5b0138e(regime);
                    bencher.iter(|| rust_42d1e654d5b0138e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42D1E654D5B0138E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42d1e654d5b0138e(regime);
                    bencher.iter(|| reference_42d1e654d5b0138e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BCE7C7DE6D3AD466.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bce7c7de6d3ad466(regime);
                    bencher.iter(|| native_bce7c7de6d3ad466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCE7C7DE6D3AD466.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bce7c7de6d3ad466(regime);
                    bencher.iter(|| rust_bce7c7de6d3ad466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCE7C7DE6D3AD466.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bce7c7de6d3ad466(regime);
                    bencher.iter(|| reference_bce7c7de6d3ad466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A32858BAEF4B5E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a32858baef4b5e5(regime);
                    bencher.iter(|| native_0a32858baef4b5e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A32858BAEF4B5E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a32858baef4b5e5(regime);
                    bencher.iter(|| rust_0a32858baef4b5e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A32858BAEF4B5E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a32858baef4b5e5(regime);
                    bencher.iter(|| reference_0a32858baef4b5e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B772B82C5F416A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b772b82c5f416a5(regime);
                    bencher.iter(|| native_1b772b82c5f416a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B772B82C5F416A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b772b82c5f416a5(regime);
                    bencher.iter(|| rust_1b772b82c5f416a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B772B82C5F416A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b772b82c5f416a5(regime);
                    bencher.iter(|| reference_1b772b82c5f416a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44010092CF4C687A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44010092cf4c687a(regime);
                    bencher.iter(|| native_44010092cf4c687a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44010092CF4C687A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44010092cf4c687a(regime);
                    bencher.iter(|| rust_44010092cf4c687a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44010092CF4C687A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44010092cf4c687a(regime);
                    bencher.iter(|| reference_44010092cf4c687a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_57469C996B15714E , RUST_57469C996B15714E , REFERENCE_57469C996B15714E , NATIVE_CD0770C0DAFC6102 , RUST_CD0770C0DAFC6102 , REFERENCE_CD0770C0DAFC6102 , NATIVE_9392E734E5AA7C02 , RUST_9392E734E5AA7C02 , REFERENCE_9392E734E5AA7C02 , NATIVE_360FCB2513E9C603 , RUST_360FCB2513E9C603 , REFERENCE_360FCB2513E9C603 , NATIVE_66CD771CE1C7571A , RUST_66CD771CE1C7571A , REFERENCE_66CD771CE1C7571A , NATIVE_A6EAC84A88E8949B , RUST_A6EAC84A88E8949B , REFERENCE_A6EAC84A88E8949B , NATIVE_1ED1A437820A54D2 , RUST_1ED1A437820A54D2 , REFERENCE_1ED1A437820A54D2 , NATIVE_B748345B54C1EAA6 , RUST_B748345B54C1EAA6 , REFERENCE_B748345B54C1EAA6 , NATIVE_5EB21DD0EF9155DE , RUST_5EB21DD0EF9155DE , REFERENCE_5EB21DD0EF9155DE , NATIVE_BC9160386D838B1B , RUST_BC9160386D838B1B , REFERENCE_BC9160386D838B1B , NATIVE_0F52A58D572DF85F , RUST_0F52A58D572DF85F , REFERENCE_0F52A58D572DF85F , NATIVE_128CEEA75E2E703B , RUST_128CEEA75E2E703B , REFERENCE_128CEEA75E2E703B , RUST_E5CB12E649D7BFC7 , REFERENCE_E5CB12E649D7BFC7 , NATIVE_53A4F3CF23262764 , RUST_53A4F3CF23262764 , REFERENCE_53A4F3CF23262764 , RUST_AE47C0B22D7C919F , REFERENCE_AE47C0B22D7C919F , NATIVE_D2FE1C5367F68CE3 , RUST_D2FE1C5367F68CE3 , REFERENCE_D2FE1C5367F68CE3 , NATIVE_D5774A6E43E224D9 , RUST_D5774A6E43E224D9 , REFERENCE_D5774A6E43E224D9 , NATIVE_36CFBAADF2FBB3C9 , RUST_36CFBAADF2FBB3C9 , REFERENCE_36CFBAADF2FBB3C9 , NATIVE_849BD47813D8C2B8 , RUST_849BD47813D8C2B8 , REFERENCE_849BD47813D8C2B8 , NATIVE_824E46840BAF9F4F , RUST_824E46840BAF9F4F , REFERENCE_824E46840BAF9F4F , NATIVE_7DDD0768FE7D9F70 , RUST_7DDD0768FE7D9F70 , REFERENCE_7DDD0768FE7D9F70 , NATIVE_C909F45CB3701163 , RUST_C909F45CB3701163 , REFERENCE_C909F45CB3701163 , NATIVE_2368A8885F3429C6 , RUST_2368A8885F3429C6 , REFERENCE_2368A8885F3429C6 , NATIVE_6BF1B099508918D5 , RUST_6BF1B099508918D5 , REFERENCE_6BF1B099508918D5 , NATIVE_372987B521C72E28 , RUST_372987B521C72E28 , REFERENCE_372987B521C72E28 , NATIVE_C2BCCFCC12AC7B90 , RUST_C2BCCFCC12AC7B90 , REFERENCE_C2BCCFCC12AC7B90 , NATIVE_1513FB8F71B4D76F , RUST_1513FB8F71B4D76F , REFERENCE_1513FB8F71B4D76F , NATIVE_42D1E654D5B0138E , RUST_42D1E654D5B0138E , REFERENCE_42D1E654D5B0138E , NATIVE_BCE7C7DE6D3AD466 , RUST_BCE7C7DE6D3AD466 , REFERENCE_BCE7C7DE6D3AD466 , NATIVE_0A32858BAEF4B5E5 , RUST_0A32858BAEF4B5E5 , REFERENCE_0A32858BAEF4B5E5 , NATIVE_1B772B82C5F416A5 , RUST_1B772B82C5F416A5 , REFERENCE_1B772B82C5F416A5 , NATIVE_44010092CF4C687A , RUST_44010092CF4C687A , REFERENCE_44010092CF4C687A] , } , } ,);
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
