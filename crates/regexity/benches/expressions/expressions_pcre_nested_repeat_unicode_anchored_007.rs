//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_unicode_anchored_007";
regexity::regex!(
    Native0,
    "^https://(?:[^/]*\\.)?mirrorservice\\.org/sites/ftp\\.debian\\.org/debian/",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^https://(?:[^/]*\\.)?mirrorservice\\.org/sites/ftp\\.debian\\.org/debian/",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^http://(?:[^/]*\\.)?freedesktop\\.org",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^http://(?:[^/]*\\.)?freedesktop\\.org",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^http://(?:[^/]*\\.)?bintray\\.com/",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^http://(?:[^/]*\\.)?bintray\\.com/", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^Goal_(?:-?[0-9]+_)?(.*)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^Goal_(?:-?[0-9]+_)?(.*)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^openjdk(?:@(\\d+(?:\\.\\d+)*))?$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^openjdk(?:@(\\d+(?:\\.\\d+)*))?$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^I have fixture collections(?: in \"(.*)\" directory)?$",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^I have fixture collections(?: in \"(.*)\" directory)?$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^\\t(?:static\\s+)?(?:[\\w:<>]+(?:\\s*[&*])?\\s+)+(\\w+?)(_?)\\(",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^\\t(?:static\\s+)?(?:[\\w:<>]+(?:\\s*[&*])?\\s+)+(\\w+?)(_?)\\(",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\A (?: [#]! .*? )? \\s* [#][#] \\s* no  \\s+ critic",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\A (?: [#]! .*? )? \\s* [#][#] \\s* no  \\s+ critic",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^find(?:\\w+)?By", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^find(?:\\w+)?By", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^@-?\\d+(\\.\\d+)?$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^@-?\\d+(\\.\\d+)?$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^I have an? \"(.*)\" page(?: with (.*) \"(.*)\")? that contains \"(.*)\"$",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^I have an? \"(.*)\" page(?: with (.*) \"(.*)\")? that contains \"(.*)\"$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^https?:[/\\\\]{2,}+[^/]++", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^https?:[/\\\\]{2,}+[^/]++", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^https?://.+/[^/]+\\.ya?ml(?:\\?[^/?]+)?$",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^https?://.+/[^/]+\\.ya?ml(?:\\?[^/?]+)?$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^rgba?\\(\\s*([+-]?\\d*\\.?\\d+)(%)?\\s+([+-]?\\d*\\.?\\d+)(%)?\\s+([+-]?\\d*\\.?\\d+)(%)?\\s*(?:\\/\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*)?\\)$",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^rgba?\\(\\s*([+-]?\\d*\\.?\\d+)(%)?\\s+([+-]?\\d*\\.?\\d+)(%)?\\s+([+-]?\\d*\\.?\\d+)(%)?\\s*(?:\\/\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*)?\\)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^rgba?\\(\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*,\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*,\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*(?:,\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*)?\\)$",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^rgba?\\(\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*,\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*,\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*(?:,\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*)?\\)$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^hsla?\\(\\s*([+-]?\\d*\\.?\\d+)(deg|rad|grad|turn)?\\s+([+-]?\\d*\\.?\\d+)%\\s+([+-]?\\d*\\.?\\d+)%\\s*(?:\\/\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*)?\\)$",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^hsla?\\(\\s*([+-]?\\d*\\.?\\d+)(deg|rad|grad|turn)?\\s+([+-]?\\d*\\.?\\d+)%\\s+([+-]?\\d*\\.?\\d+)%\\s*(?:\\/\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*)?\\)$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^hsla?\\(\\s*([+-]?\\d*\\.?\\d+)(deg|rad|grad|turn)?\\s*,\\s*([+-]?\\d*\\.?\\d+)%\\s*,\\s*([+-]?\\d*\\.?\\d+)%\\s*(?:,\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*)?\\)$",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^hsla?\\(\\s*([+-]?\\d*\\.?\\d+)(deg|rad|grad|turn)?\\s*,\\s*([+-]?\\d*\\.?\\d+)%\\s*,\\s*([+-]?\\d*\\.?\\d+)%\\s*(?:,\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*)?\\)$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^https?://play\\.(?:(?:\\w)+\\.)?(google)\\.com(?:/)?/store/apps/",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^https?://play\\.(?:(?:\\w)+\\.)?(google)\\.com(?:/)?/store/apps/",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^https?://(?:[^/]*\\.)?apache\\.org/dyn/closer\\.(?:cgi|lua)\\?path=/?(.*)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^https?://(?:[^/]*\\.)?apache\\.org/dyn/closer\\.(?:cgi|lua)\\?path=/?(.*)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^'\\d\\d\\d\\d-\\d\\d-\\d\\d \\d\\d:\\d\\d:\\d\\d(\\.\\d{1,6})?'$",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^'\\d\\d\\d\\d-\\d\\d-\\d\\d \\d\\d:\\d\\d:\\d\\d(\\.\\d{1,6})?'$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\/index.php(?:\\?.*)?$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\/index.php(?:\\?.*)?$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\Ahttps://(?:cran|cloud)\\.r-project\\.org/src/contrib/(?:Archive/[^/]+/)?([^/_]+)_([^/]+)\\.tar\\.gz\\z",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\Ahttps://(?:cran|cloud)\\.r-project\\.org/src/contrib/(?:Archive/[^/]+/)?([^/_]+)_([^/]+)\\.tar\\.gz\\z",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\A(?:[a-z][a-z0-9+.-]*://(?:[^@/]+@)?github\\.com/|(?:[^@/]+@)?github\\.com:)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\A(?:[a-z][a-z0-9+.-]*://(?:[^@/]+@)?github\\.com/|(?:[^@/]+@)?github\\.com:)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(?i:\\b(on|off|((is\\s+)?not\\s+)?null)\\b)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(?i:\\b(on|off|((is\\s+)?not\\s+)?null)\\b)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?i:\\b(begin(\\s+work)?|start\\s+transaction|commit(\\s+work)?|rollback(\\s+work)?)\\b)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?i:\\b(begin(\\s+work)?|start\\s+transaction|commit(\\s+work)?|rollback(\\s+work)?)\\b)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(?i:\\b(select(\\s+(all|distinct))?|insert\\s+(ignore\\s+)?into|update|delete|from|set|where|group\\s+by|or|like|and|union(\\s+all)?|having|order\\s+by|limit|cross\\s+join|join|straight_join|(inner|(left|right|full)(\\s+outer)?)\\s+join|natural(\\s+(inner|(left|right|full)(\\s+outer)?))?\\s+join)\\b)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(?i:\\b(select(\\s+(all|distinct))?|insert\\s+(ignore\\s+)?into|update|delete|from|set|where|group\\s+by|or|like|and|union(\\s+all)?|having|order\\s+by|limit|cross\\s+join|join|straight_join|(inner|(left|right|full)(\\s+outer)?)\\s+join|natural(\\s+(inner|(left|right|full)(\\s+outer)?))?\\s+join)\\b)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(?i:\\b((?:primary|foreign)\\s+key|references|on\\sdelete(\\s+cascade)?|nocheck|check|constraint|match|collate|default)\\b)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(?i:\\b((?:primary|foreign)\\s+key|references|on\\sdelete(\\s+cascade)?|nocheck|check|constraint|match|collate|default)\\b)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\b(ruby|lua|p(?:erl|hp|ython))-?(\\d[\\d.]*)?\\b",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\b(ruby|lua|p(?:erl|hp|ython))-?(\\d[\\d.]*)?\\b",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\b\\w+(:|\\s-+>)\\s%s(:%d)?\\s\\t(\\w+)?:\\s%s\\s\\t(\\w+)?:\\s%s",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\b\\w+(:|\\s-+>)\\s%s(:%d)?\\s\\t(\\w+)?:\\s%s\\s\\t(\\w+)?:\\s%s",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\b\\d+(\\.\\d+)?([eE][+-]?\\d+)?\\b",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\b\\d+(\\.\\d+)?([eE][+-]?\\d+)?\\b",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\b\\d+(\\.\\d+)?\\s?[V°CF]?\\b", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\b\\d+(\\.\\d+)?\\s?[V°CF]?\\b", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\b\\d+(?i:e\\d+)?\\b", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\b\\d+(?i:e\\d+)?\\b", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12601usize,
        id: "9391ff0dab2b6e8a",
        pattern: "^https://(?:[^/]*\\.)?mirrorservice\\.org/sites/ftp\\.debian\\.org/debian/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12577usize,
        id: "bdf807d91ea3f66d",
        pattern: "^http://(?:[^/]*\\.)?freedesktop\\.org",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12576usize,
        id: "df5d90c5c4c65ac4",
        pattern: "^http://(?:[^/]*\\.)?bintray\\.com/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 10725usize,
        id: "835fd0f3fa8b147d",
        pattern: "^Goal_(?:-?[0-9]+_)?(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/DBStats/MySQLMetadataProvider.php",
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
        index: 12757usize,
        id: "8b3a390fb95f9e04",
        pattern: "^openjdk(?:@(\\d+(?:\\.\\d+)*))?$",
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
        index: 10756usize,
        id: "ab3640c188b5f034",
        pattern: "^I have fixture collections(?: in \"(.*)\" directory)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 12291usize,
        id: "0ba94eb299026ca2",
        pattern: "^\\t(?:static\\s+)?(?:[\\w:<>]+(?:\\s*[&*])?\\s+)+(\\w+?)(_?)\\(",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/turbo-ext/bin/side-by-side.php",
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
        index: 6945usize,
        id: "722edc971abb783d",
        pattern: "\\A (?: [#]! .*? )? \\s* [#][#] \\s* no  \\s+ critic",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Annotation.pm",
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
        index: 12516usize,
        id: "ba797132a5a81956",
        pattern: "^find(?:\\w+)?By",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/ORM/Table.php",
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
        index: 10640usize,
        id: "ea82dd56481c6f25",
        pattern: "^@-?\\d+(\\.\\d+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/PHPStan/Rules/NativeTimeReadHelper.php",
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
        index: 10753usize,
        id: "773372dee3d04388",
        pattern: "^I have an? \"(.*)\" page(?: with (.*) \"(.*)\")? that contains \"(.*)\"$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 12655usize,
        id: "866cf6bd4f053170",
        pattern: "^https?:[/\\\\]{2,}+[^/]++",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Security/Http/HttpUtils.php",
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
        index: 12640usize,
        id: "80e5336e598bc6cc",
        pattern: "^https?://.+/[^/]+\\.ya?ml(?:\\?[^/?]+)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/livecheck/strategy/electron_builder.rb",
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
        index: 12834usize,
        id: "178dca342591ce2d",
        pattern: "^rgba?\\(\\s*([+-]?\\d*\\.?\\d+)(%)?\\s+([+-]?\\d*\\.?\\d+)(%)?\\s+([+-]?\\d*\\.?\\d+)(%)?\\s*(?:\\/\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*)?\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-duotone.php",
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
        index: 12833usize,
        id: "6e8364c6710ec716",
        pattern: "^rgba?\\(\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*,\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*,\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*(?:,\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*)?\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-duotone.php",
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
        index: 12568usize,
        id: "dbc978e0a43224da",
        pattern: "^hsla?\\(\\s*([+-]?\\d*\\.?\\d+)(deg|rad|grad|turn)?\\s+([+-]?\\d*\\.?\\d+)%\\s+([+-]?\\d*\\.?\\d+)%\\s*(?:\\/\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*)?\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-duotone.php",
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
        index: 12567usize,
        id: "fcce14dc4586926b",
        pattern: "^hsla?\\(\\s*([+-]?\\d*\\.?\\d+)(deg|rad|grad|turn)?\\s*,\\s*([+-]?\\d*\\.?\\d+)%\\s*,\\s*([+-]?\\d*\\.?\\d+)%\\s*(?:,\\s*([+-]?\\d*\\.?\\d+)(%)?\\s*)?\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-duotone.php",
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
        index: 12651usize,
        id: "41ae11256412589f",
        pattern: "^https?://play\\.(?:(?:\\w)+\\.)?(google)\\.com(?:/)?/store/apps/",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/google_play_app_onebox.rb",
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
        index: 12632usize,
        id: "0cb4b682d86b864f",
        pattern: "^https?://(?:[^/]*\\.)?apache\\.org/dyn/closer\\.(?:cgi|lua)\\?path=/?(.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 8727usize,
        id: "b1cc95b76d7a48e4",
        pattern: "^'\\d\\d\\d\\d-\\d\\d-\\d\\d \\d\\d:\\d\\d:\\d\\d(\\.\\d{1,6})?'$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Table/Table.php",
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
        index: 11837usize,
        id: "56c09c407fe38e8e",
        pattern: "^\\/index.php(?:\\?.*)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Dispatcher.php",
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
        index: 7218usize,
        id: "eff7c9eea54804e7",
        pattern: "\\Ahttps://(?:cran|cloud)\\.r-project\\.org/src/contrib/(?:Archive/[^/]+/)?([^/_]+)_([^/]+)\\.tar\\.gz\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 6995usize,
        id: "af0e09c7b6a314e5",
        pattern: "\\A(?:[a-z][a-z0-9+.-]*://(?:[^@/]+@)?github\\.com/|(?:[^@/]+@)?github\\.com:)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/tap.rb",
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
        index: 1606usize,
        id: "e57f179ffe5b77dd",
        pattern: "(?i:\\b(on|off|((is\\s+)?not\\s+)?null)\\b)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/asg017/sqlite-vec/blob/04d28bd21773981e2d266bbf6aa4efbd011eb4f6/site/sqlite.tmlanguage.json",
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
        index: 1604usize,
        id: "8677f20a3f965c74",
        pattern: "(?i:\\b(begin(\\s+work)?|start\\s+transaction|commit(\\s+work)?|rollback(\\s+work)?)\\b)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/asg017/sqlite-vec/blob/04d28bd21773981e2d266bbf6aa4efbd011eb4f6/site/sqlite.tmlanguage.json",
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
        index: 1607usize,
        id: "332c9ef2a700f569",
        pattern: "(?i:\\b(select(\\s+(all|distinct))?|insert\\s+(ignore\\s+)?into|update|delete|from|set|where|group\\s+by|or|like|and|union(\\s+all)?|having|order\\s+by|limit|cross\\s+join|join|straight_join|(inner|(left|right|full)(\\s+outer)?)\\s+join|natural(\\s+(inner|(left|right|full)(\\s+outer)?))?\\s+join)\\b)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/asg017/sqlite-vec/blob/04d28bd21773981e2d266bbf6aa4efbd011eb4f6/site/sqlite.tmlanguage.json",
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
        index: 1603usize,
        id: "88149d0250081aa7",
        pattern: "(?i:\\b((?:primary|foreign)\\s+key|references|on\\sdelete(\\s+cascade)?|nocheck|check|constraint|match|collate|default)\\b)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/asg017/sqlite-vec/blob/04d28bd21773981e2d266bbf6aa4efbd011eb4f6/site/sqlite.tmlanguage.json",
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
        index: 7739usize,
        id: "a6e0a711cab2eab1",
        pattern: "\\b(ruby|lua|p(?:erl|hp|ython))-?(\\d[\\d.]*)?\\b",
        engine: "Perl Regexp",
        url: "https://github.com/beyondgrep/ack3/blob/48528db42f9b73f61b829842c4d6d0cb8fc54ced/garage/ack-1.96",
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
        index: 7858usize,
        id: "b8492124b6869d6d",
        pattern: "\\b\\w+(:|\\s-+>)\\s%s(:%d)?\\s\\t(\\w+)?:\\s%s\\s\\t(\\w+)?:\\s%s",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_triton_mal_sshdoor.yar",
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
        index: 7843usize,
        id: "fcf90cd1540b93fb",
        pattern: "\\b\\d+(\\.\\d+)?([eE][+-]?\\d+)?\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/confluentinc/vscode/blob/9c7563e959509c00d1afb550cff73005810304e6/flinksql.tmLanguage.json",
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
        index: 7844usize,
        id: "32bb5b112f2b795b",
        pattern: "\\b\\d+(\\.\\d+)?\\s?[V°CF]?\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/TerosTechnology/vscode-terosHDL/blob/504877a59819644f9c7ae204fbe88cc5854951e5/syntaxes/log.tmLanguage.json",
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
        index: 7842usize,
        id: "707a1d7303e33550",
        pattern: "\\b\\d+(?i:e\\d+)?\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Digital-EDA/Digital-IDE/blob/a2ac69c5c589929ca92d5b50a6f3c44535a394bb/syntaxes/vvp.tmLanguage.json",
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
    fn setup_rust_9391ff0dab2b6e8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9391FF0DAB2B6E8A,
        GROUP_NAME,
        "count_rust_https_mirrorservice_org_site_9391ff0dab2b6e8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9391ff0dab2b6e8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9391ff0dab2b6e8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9391ff0dab2b6e8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9391ff0dab2b6e8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9391ff0dab2b6e8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9391ff0dab2b6e8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9391ff0dab2b6e8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9391ff0dab2b6e8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9391ff0dab2b6e8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9391ff0dab2b6e8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9391ff0dab2b6e8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9391ff0dab2b6e8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9391ff0dab2b6e8a)]
    fn rust_9391ff0dab2b6e8a(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9391ff0dab2b6e8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9391ff0dab2b6e8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9391FF0DAB2B6E8A,
        GROUP_NAME,
        "count_rust_https_mirrorservice_org_site_9391ff0dab2b6e8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9391ff0dab2b6e8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9391ff0dab2b6e8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9391ff0dab2b6e8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9391ff0dab2b6e8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9391ff0dab2b6e8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9391ff0dab2b6e8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9391ff0dab2b6e8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9391ff0dab2b6e8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9391ff0dab2b6e8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9391ff0dab2b6e8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9391ff0dab2b6e8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9391ff0dab2b6e8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9391ff0dab2b6e8a)]
    fn reference_9391ff0dab2b6e8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9391ff0dab2b6e8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdf807d91ea3f66d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDF807D91EA3F66D,
        GROUP_NAME,
        "count_rust_http_freedesktop_org_bdf807d91ea3f66d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdf807d91ea3f66d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdf807d91ea3f66d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdf807d91ea3f66d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdf807d91ea3f66d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdf807d91ea3f66d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdf807d91ea3f66d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdf807d91ea3f66d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdf807d91ea3f66d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdf807d91ea3f66d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdf807d91ea3f66d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdf807d91ea3f66d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdf807d91ea3f66d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdf807d91ea3f66d)]
    fn rust_bdf807d91ea3f66d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdf807d91ea3f66d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdf807d91ea3f66d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDF807D91EA3F66D,
        GROUP_NAME,
        "count_rust_http_freedesktop_org_bdf807d91ea3f66d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdf807d91ea3f66d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdf807d91ea3f66d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdf807d91ea3f66d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdf807d91ea3f66d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdf807d91ea3f66d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdf807d91ea3f66d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdf807d91ea3f66d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdf807d91ea3f66d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdf807d91ea3f66d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdf807d91ea3f66d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdf807d91ea3f66d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdf807d91ea3f66d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdf807d91ea3f66d)]
    fn reference_bdf807d91ea3f66d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdf807d91ea3f66d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df5d90c5c4c65ac4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF5D90C5C4C65AC4,
        GROUP_NAME,
        "count_rust_http_bintray_com_df5d90c5c4c65ac4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df5d90c5c4c65ac4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df5d90c5c4c65ac4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df5d90c5c4c65ac4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df5d90c5c4c65ac4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df5d90c5c4c65ac4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df5d90c5c4c65ac4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df5d90c5c4c65ac4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df5d90c5c4c65ac4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df5d90c5c4c65ac4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df5d90c5c4c65ac4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df5d90c5c4c65ac4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df5d90c5c4c65ac4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df5d90c5c4c65ac4)]
    fn rust_df5d90c5c4c65ac4(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df5d90c5c4c65ac4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df5d90c5c4c65ac4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF5D90C5C4C65AC4,
        GROUP_NAME,
        "count_rust_http_bintray_com_df5d90c5c4c65ac4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df5d90c5c4c65ac4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df5d90c5c4c65ac4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df5d90c5c4c65ac4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df5d90c5c4c65ac4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df5d90c5c4c65ac4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df5d90c5c4c65ac4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df5d90c5c4c65ac4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df5d90c5c4c65ac4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df5d90c5c4c65ac4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df5d90c5c4c65ac4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df5d90c5c4c65ac4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df5d90c5c4c65ac4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df5d90c5c4c65ac4)]
    fn reference_df5d90c5c4c65ac4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df5d90c5c4c65ac4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_835fd0f3fa8b147d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_835FD0F3FA8B147D,
        GROUP_NAME,
        "count_pcre_goal_0_9_835fd0f3fa8b147d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_835fd0f3fa8b147d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_835fd0f3fa8b147d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_835fd0f3fa8b147d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_835fd0f3fa8b147d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_835fd0f3fa8b147d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_835fd0f3fa8b147d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_835fd0f3fa8b147d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_835fd0f3fa8b147d)]
    #[bench::space_run(args = (8usize), setup = setup_native_835fd0f3fa8b147d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_835fd0f3fa8b147d)]
    #[bench::alternating(args = (10usize), setup = setup_native_835fd0f3fa8b147d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_835fd0f3fa8b147d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_835fd0f3fa8b147d)]
    fn native_835fd0f3fa8b147d(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_835fd0f3fa8b147d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_835fd0f3fa8b147d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_835FD0F3FA8B147D,
        GROUP_NAME,
        "count_rust_goal_0_9_835fd0f3fa8b147d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_835fd0f3fa8b147d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_835fd0f3fa8b147d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_835fd0f3fa8b147d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_835fd0f3fa8b147d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_835fd0f3fa8b147d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_835fd0f3fa8b147d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_835fd0f3fa8b147d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_835fd0f3fa8b147d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_835fd0f3fa8b147d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_835fd0f3fa8b147d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_835fd0f3fa8b147d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_835fd0f3fa8b147d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_835fd0f3fa8b147d)]
    fn rust_835fd0f3fa8b147d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_835fd0f3fa8b147d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_835fd0f3fa8b147d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_835FD0F3FA8B147D,
        GROUP_NAME,
        "count_rust_goal_0_9_835fd0f3fa8b147d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_835fd0f3fa8b147d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_835fd0f3fa8b147d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_835fd0f3fa8b147d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_835fd0f3fa8b147d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_835fd0f3fa8b147d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_835fd0f3fa8b147d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_835fd0f3fa8b147d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_835fd0f3fa8b147d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_835fd0f3fa8b147d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_835fd0f3fa8b147d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_835fd0f3fa8b147d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_835fd0f3fa8b147d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_835fd0f3fa8b147d)]
    fn reference_835fd0f3fa8b147d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_835fd0f3fa8b147d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b3a390fb95f9e04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B3A390FB95F9E04,
        GROUP_NAME,
        "count_pcre_openjdk_d_d_8b3a390fb95f9e04"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b3a390fb95f9e04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b3a390fb95f9e04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b3a390fb95f9e04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b3a390fb95f9e04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b3a390fb95f9e04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b3a390fb95f9e04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b3a390fb95f9e04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b3a390fb95f9e04)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b3a390fb95f9e04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b3a390fb95f9e04)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b3a390fb95f9e04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b3a390fb95f9e04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b3a390fb95f9e04)]
    fn native_8b3a390fb95f9e04(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b3a390fb95f9e04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b3a390fb95f9e04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B3A390FB95F9E04,
        GROUP_NAME,
        "count_rust_openjdk_d_d_8b3a390fb95f9e04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b3a390fb95f9e04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b3a390fb95f9e04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b3a390fb95f9e04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b3a390fb95f9e04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b3a390fb95f9e04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b3a390fb95f9e04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b3a390fb95f9e04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b3a390fb95f9e04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b3a390fb95f9e04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b3a390fb95f9e04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b3a390fb95f9e04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b3a390fb95f9e04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b3a390fb95f9e04)]
    fn rust_8b3a390fb95f9e04(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b3a390fb95f9e04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b3a390fb95f9e04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B3A390FB95F9E04,
        GROUP_NAME,
        "count_rust_openjdk_d_d_8b3a390fb95f9e04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b3a390fb95f9e04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b3a390fb95f9e04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b3a390fb95f9e04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b3a390fb95f9e04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b3a390fb95f9e04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b3a390fb95f9e04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b3a390fb95f9e04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b3a390fb95f9e04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b3a390fb95f9e04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b3a390fb95f9e04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b3a390fb95f9e04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b3a390fb95f9e04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b3a390fb95f9e04)]
    fn reference_8b3a390fb95f9e04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b3a390fb95f9e04"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ab3640c188b5f034(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AB3640C188B5F034,
        GROUP_NAME,
        "count_pcre_i_have_fixture_collections_ab3640c188b5f034"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ab3640c188b5f034)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ab3640c188b5f034)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ab3640c188b5f034)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ab3640c188b5f034)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ab3640c188b5f034)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ab3640c188b5f034)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ab3640c188b5f034)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ab3640c188b5f034)]
    #[bench::space_run(args = (8usize), setup = setup_native_ab3640c188b5f034)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ab3640c188b5f034)]
    #[bench::alternating(args = (10usize), setup = setup_native_ab3640c188b5f034)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ab3640c188b5f034)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ab3640c188b5f034)]
    fn native_ab3640c188b5f034(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ab3640c188b5f034"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab3640c188b5f034(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB3640C188B5F034,
        GROUP_NAME,
        "count_rust_i_have_fixture_collections_ab3640c188b5f034"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab3640c188b5f034)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab3640c188b5f034)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab3640c188b5f034)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab3640c188b5f034)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab3640c188b5f034)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab3640c188b5f034)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab3640c188b5f034)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab3640c188b5f034)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab3640c188b5f034)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab3640c188b5f034)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab3640c188b5f034)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab3640c188b5f034)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab3640c188b5f034)]
    fn rust_ab3640c188b5f034(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab3640c188b5f034"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab3640c188b5f034(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB3640C188B5F034,
        GROUP_NAME,
        "count_rust_i_have_fixture_collections_ab3640c188b5f034"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab3640c188b5f034)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab3640c188b5f034)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab3640c188b5f034)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab3640c188b5f034)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab3640c188b5f034)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab3640c188b5f034)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab3640c188b5f034)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab3640c188b5f034)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab3640c188b5f034)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab3640c188b5f034)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab3640c188b5f034)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab3640c188b5f034)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab3640c188b5f034)]
    fn reference_ab3640c188b5f034(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab3640c188b5f034"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ba94eb299026ca2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BA94EB299026CA2,
        GROUP_NAME,
        "count_rust_t_static_s_w_0ba94eb299026ca2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ba94eb299026ca2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ba94eb299026ca2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ba94eb299026ca2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ba94eb299026ca2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ba94eb299026ca2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ba94eb299026ca2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ba94eb299026ca2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ba94eb299026ca2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ba94eb299026ca2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ba94eb299026ca2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ba94eb299026ca2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ba94eb299026ca2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ba94eb299026ca2)]
    fn rust_0ba94eb299026ca2(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ba94eb299026ca2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ba94eb299026ca2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BA94EB299026CA2,
        GROUP_NAME,
        "count_rust_t_static_s_w_0ba94eb299026ca2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ba94eb299026ca2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ba94eb299026ca2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ba94eb299026ca2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ba94eb299026ca2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ba94eb299026ca2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ba94eb299026ca2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ba94eb299026ca2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ba94eb299026ca2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ba94eb299026ca2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ba94eb299026ca2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ba94eb299026ca2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ba94eb299026ca2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ba94eb299026ca2)]
    fn reference_0ba94eb299026ca2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ba94eb299026ca2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_722edc971abb783d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_722EDC971ABB783D,
        GROUP_NAME,
        "count_rust_a_s_s_no_722edc971abb783d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_722edc971abb783d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_722edc971abb783d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_722edc971abb783d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_722edc971abb783d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_722edc971abb783d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_722edc971abb783d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_722edc971abb783d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_722edc971abb783d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_722edc971abb783d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_722edc971abb783d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_722edc971abb783d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_722edc971abb783d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_722edc971abb783d)]
    fn rust_722edc971abb783d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_722edc971abb783d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_722edc971abb783d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_722EDC971ABB783D,
        GROUP_NAME,
        "count_rust_a_s_s_no_722edc971abb783d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_722edc971abb783d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_722edc971abb783d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_722edc971abb783d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_722edc971abb783d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_722edc971abb783d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_722edc971abb783d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_722edc971abb783d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_722edc971abb783d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_722edc971abb783d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_722edc971abb783d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_722edc971abb783d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_722edc971abb783d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_722edc971abb783d)]
    fn reference_722edc971abb783d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_722edc971abb783d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba797132a5a81956(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA797132A5A81956,
        GROUP_NAME,
        "count_rust_find_w_by_ba797132a5a81956"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba797132a5a81956)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba797132a5a81956)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba797132a5a81956)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba797132a5a81956)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba797132a5a81956)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba797132a5a81956)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba797132a5a81956)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba797132a5a81956)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba797132a5a81956)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba797132a5a81956)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba797132a5a81956)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba797132a5a81956)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba797132a5a81956)]
    fn rust_ba797132a5a81956(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba797132a5a81956"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba797132a5a81956(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA797132A5A81956,
        GROUP_NAME,
        "count_rust_find_w_by_ba797132a5a81956"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba797132a5a81956)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba797132a5a81956)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba797132a5a81956)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba797132a5a81956)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba797132a5a81956)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba797132a5a81956)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba797132a5a81956)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba797132a5a81956)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba797132a5a81956)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba797132a5a81956)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba797132a5a81956)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba797132a5a81956)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba797132a5a81956)]
    fn reference_ba797132a5a81956(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba797132a5a81956"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea82dd56481c6f25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EA82DD56481C6F25, GROUP_NAME, "count_pcre_d_d_ea82dd56481c6f25")]
    #[bench::empty(args = (0usize), setup = setup_native_ea82dd56481c6f25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea82dd56481c6f25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea82dd56481c6f25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea82dd56481c6f25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea82dd56481c6f25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea82dd56481c6f25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea82dd56481c6f25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea82dd56481c6f25)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea82dd56481c6f25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea82dd56481c6f25)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea82dd56481c6f25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea82dd56481c6f25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea82dd56481c6f25)]
    fn native_ea82dd56481c6f25(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea82dd56481c6f25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea82dd56481c6f25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EA82DD56481C6F25, GROUP_NAME, "count_rust_d_d_ea82dd56481c6f25")]
    #[bench::empty(args = (0usize), setup = setup_rust_ea82dd56481c6f25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea82dd56481c6f25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea82dd56481c6f25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea82dd56481c6f25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea82dd56481c6f25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea82dd56481c6f25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea82dd56481c6f25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea82dd56481c6f25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea82dd56481c6f25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea82dd56481c6f25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea82dd56481c6f25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea82dd56481c6f25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea82dd56481c6f25)]
    fn rust_ea82dd56481c6f25(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea82dd56481c6f25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea82dd56481c6f25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA82DD56481C6F25,
        GROUP_NAME,
        "count_rust_d_d_ea82dd56481c6f25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea82dd56481c6f25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea82dd56481c6f25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea82dd56481c6f25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea82dd56481c6f25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea82dd56481c6f25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea82dd56481c6f25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea82dd56481c6f25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea82dd56481c6f25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea82dd56481c6f25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea82dd56481c6f25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea82dd56481c6f25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea82dd56481c6f25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea82dd56481c6f25)]
    fn reference_ea82dd56481c6f25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea82dd56481c6f25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_773372dee3d04388(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_773372DEE3D04388,
        GROUP_NAME,
        "count_pcre_i_have_an_page_773372dee3d04388"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_773372dee3d04388)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_773372dee3d04388)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_773372dee3d04388)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_773372dee3d04388)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_773372dee3d04388)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_773372dee3d04388)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_773372dee3d04388)]
    #[bench::zero_run(args = (7usize), setup = setup_native_773372dee3d04388)]
    #[bench::space_run(args = (8usize), setup = setup_native_773372dee3d04388)]
    #[bench::newline_run(args = (9usize), setup = setup_native_773372dee3d04388)]
    #[bench::alternating(args = (10usize), setup = setup_native_773372dee3d04388)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_773372dee3d04388)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_773372dee3d04388)]
    fn native_773372dee3d04388(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_773372dee3d04388"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_773372dee3d04388(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_773372DEE3D04388,
        GROUP_NAME,
        "count_rust_i_have_an_page_773372dee3d04388"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_773372dee3d04388)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_773372dee3d04388)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_773372dee3d04388)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_773372dee3d04388)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_773372dee3d04388)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_773372dee3d04388)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_773372dee3d04388)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_773372dee3d04388)]
    #[bench::space_run(args = (8usize), setup = setup_rust_773372dee3d04388)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_773372dee3d04388)]
    #[bench::alternating(args = (10usize), setup = setup_rust_773372dee3d04388)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_773372dee3d04388)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_773372dee3d04388)]
    fn rust_773372dee3d04388(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_773372dee3d04388"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_773372dee3d04388(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_773372DEE3D04388,
        GROUP_NAME,
        "count_rust_i_have_an_page_773372dee3d04388"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_773372dee3d04388)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_773372dee3d04388)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_773372dee3d04388)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_773372dee3d04388)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_773372dee3d04388)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_773372dee3d04388)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_773372dee3d04388)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_773372dee3d04388)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_773372dee3d04388)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_773372dee3d04388)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_773372dee3d04388)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_773372dee3d04388)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_773372dee3d04388)]
    fn reference_773372dee3d04388(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_773372dee3d04388"
        );
        std::hint::black_box(result)
    }
    fn setup_native_866cf6bd4f053170(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_866CF6BD4F053170,
        GROUP_NAME,
        "count_pcre_https_2_866cf6bd4f053170"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_866cf6bd4f053170)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_866cf6bd4f053170)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_866cf6bd4f053170)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_866cf6bd4f053170)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_866cf6bd4f053170)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_866cf6bd4f053170)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_866cf6bd4f053170)]
    #[bench::zero_run(args = (7usize), setup = setup_native_866cf6bd4f053170)]
    #[bench::space_run(args = (8usize), setup = setup_native_866cf6bd4f053170)]
    #[bench::newline_run(args = (9usize), setup = setup_native_866cf6bd4f053170)]
    #[bench::alternating(args = (10usize), setup = setup_native_866cf6bd4f053170)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_866cf6bd4f053170)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_866cf6bd4f053170)]
    fn native_866cf6bd4f053170(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_866cf6bd4f053170"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_866cf6bd4f053170(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_866CF6BD4F053170,
        GROUP_NAME,
        "count_rust_https_2_866cf6bd4f053170"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_866cf6bd4f053170)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_866cf6bd4f053170)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_866cf6bd4f053170)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_866cf6bd4f053170)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_866cf6bd4f053170)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_866cf6bd4f053170)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_866cf6bd4f053170)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_866cf6bd4f053170)]
    #[bench::space_run(args = (8usize), setup = setup_rust_866cf6bd4f053170)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_866cf6bd4f053170)]
    #[bench::alternating(args = (10usize), setup = setup_rust_866cf6bd4f053170)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_866cf6bd4f053170)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_866cf6bd4f053170)]
    fn rust_866cf6bd4f053170(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_866cf6bd4f053170"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_866cf6bd4f053170(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_866CF6BD4F053170,
        GROUP_NAME,
        "count_rust_https_2_866cf6bd4f053170"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_866cf6bd4f053170)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_866cf6bd4f053170)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_866cf6bd4f053170)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_866cf6bd4f053170)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_866cf6bd4f053170)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_866cf6bd4f053170)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_866cf6bd4f053170)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_866cf6bd4f053170)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_866cf6bd4f053170)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_866cf6bd4f053170)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_866cf6bd4f053170)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_866cf6bd4f053170)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_866cf6bd4f053170)]
    fn reference_866cf6bd4f053170(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_866cf6bd4f053170"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80e5336e598bc6cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80E5336E598BC6CC,
        GROUP_NAME,
        "count_pcre_https_ya_ml_80e5336e598bc6cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80e5336e598bc6cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80e5336e598bc6cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80e5336e598bc6cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80e5336e598bc6cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80e5336e598bc6cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80e5336e598bc6cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80e5336e598bc6cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80e5336e598bc6cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_80e5336e598bc6cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80e5336e598bc6cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_80e5336e598bc6cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80e5336e598bc6cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80e5336e598bc6cc)]
    fn native_80e5336e598bc6cc(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80e5336e598bc6cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80e5336e598bc6cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80E5336E598BC6CC,
        GROUP_NAME,
        "count_rust_https_ya_ml_80e5336e598bc6cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80e5336e598bc6cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80e5336e598bc6cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80e5336e598bc6cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80e5336e598bc6cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80e5336e598bc6cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80e5336e598bc6cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80e5336e598bc6cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80e5336e598bc6cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80e5336e598bc6cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80e5336e598bc6cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80e5336e598bc6cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80e5336e598bc6cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80e5336e598bc6cc)]
    fn rust_80e5336e598bc6cc(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80e5336e598bc6cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80e5336e598bc6cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80E5336E598BC6CC,
        GROUP_NAME,
        "count_rust_https_ya_ml_80e5336e598bc6cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80e5336e598bc6cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80e5336e598bc6cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80e5336e598bc6cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80e5336e598bc6cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80e5336e598bc6cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80e5336e598bc6cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80e5336e598bc6cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80e5336e598bc6cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80e5336e598bc6cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80e5336e598bc6cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80e5336e598bc6cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80e5336e598bc6cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80e5336e598bc6cc)]
    fn reference_80e5336e598bc6cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80e5336e598bc6cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_178dca342591ce2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_178DCA342591CE2D,
        GROUP_NAME,
        "count_pcre_rgba_s_d_d_178dca342591ce2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_178dca342591ce2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_178dca342591ce2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_178dca342591ce2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_178dca342591ce2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_178dca342591ce2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_178dca342591ce2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_178dca342591ce2d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_178dca342591ce2d)]
    #[bench::space_run(args = (8usize), setup = setup_native_178dca342591ce2d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_178dca342591ce2d)]
    #[bench::alternating(args = (10usize), setup = setup_native_178dca342591ce2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_178dca342591ce2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_178dca342591ce2d)]
    fn native_178dca342591ce2d(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_178dca342591ce2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_178dca342591ce2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_178DCA342591CE2D,
        GROUP_NAME,
        "count_rust_rgba_s_d_d_178dca342591ce2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_178dca342591ce2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_178dca342591ce2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_178dca342591ce2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_178dca342591ce2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_178dca342591ce2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_178dca342591ce2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_178dca342591ce2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_178dca342591ce2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_178dca342591ce2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_178dca342591ce2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_178dca342591ce2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_178dca342591ce2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_178dca342591ce2d)]
    fn rust_178dca342591ce2d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_178dca342591ce2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_178dca342591ce2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_178DCA342591CE2D,
        GROUP_NAME,
        "count_rust_rgba_s_d_d_178dca342591ce2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_178dca342591ce2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_178dca342591ce2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_178dca342591ce2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_178dca342591ce2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_178dca342591ce2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_178dca342591ce2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_178dca342591ce2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_178dca342591ce2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_178dca342591ce2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_178dca342591ce2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_178dca342591ce2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_178dca342591ce2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_178dca342591ce2d)]
    fn reference_178dca342591ce2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_178dca342591ce2d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e8364c6710ec716(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E8364C6710EC716,
        GROUP_NAME,
        "count_pcre_rgba_s_d_d_6e8364c6710ec716"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e8364c6710ec716)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e8364c6710ec716)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e8364c6710ec716)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e8364c6710ec716)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e8364c6710ec716)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e8364c6710ec716)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e8364c6710ec716)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e8364c6710ec716)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e8364c6710ec716)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e8364c6710ec716)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e8364c6710ec716)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e8364c6710ec716)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e8364c6710ec716)]
    fn native_6e8364c6710ec716(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e8364c6710ec716"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e8364c6710ec716(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E8364C6710EC716,
        GROUP_NAME,
        "count_rust_rgba_s_d_d_6e8364c6710ec716"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e8364c6710ec716)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e8364c6710ec716)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e8364c6710ec716)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e8364c6710ec716)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e8364c6710ec716)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e8364c6710ec716)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e8364c6710ec716)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e8364c6710ec716)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e8364c6710ec716)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e8364c6710ec716)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e8364c6710ec716)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e8364c6710ec716)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e8364c6710ec716)]
    fn rust_6e8364c6710ec716(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e8364c6710ec716"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e8364c6710ec716(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E8364C6710EC716,
        GROUP_NAME,
        "count_rust_rgba_s_d_d_6e8364c6710ec716"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e8364c6710ec716)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e8364c6710ec716)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e8364c6710ec716)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e8364c6710ec716)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e8364c6710ec716)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e8364c6710ec716)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e8364c6710ec716)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e8364c6710ec716)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e8364c6710ec716)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e8364c6710ec716)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e8364c6710ec716)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e8364c6710ec716)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e8364c6710ec716)]
    fn reference_6e8364c6710ec716(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e8364c6710ec716"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dbc978e0a43224da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DBC978E0A43224DA,
        GROUP_NAME,
        "count_pcre_hsla_s_d_d_dbc978e0a43224da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dbc978e0a43224da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dbc978e0a43224da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dbc978e0a43224da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dbc978e0a43224da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dbc978e0a43224da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dbc978e0a43224da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dbc978e0a43224da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dbc978e0a43224da)]
    #[bench::space_run(args = (8usize), setup = setup_native_dbc978e0a43224da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dbc978e0a43224da)]
    #[bench::alternating(args = (10usize), setup = setup_native_dbc978e0a43224da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dbc978e0a43224da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dbc978e0a43224da)]
    fn native_dbc978e0a43224da(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dbc978e0a43224da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbc978e0a43224da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBC978E0A43224DA,
        GROUP_NAME,
        "count_rust_hsla_s_d_d_dbc978e0a43224da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbc978e0a43224da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbc978e0a43224da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbc978e0a43224da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbc978e0a43224da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbc978e0a43224da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbc978e0a43224da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbc978e0a43224da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbc978e0a43224da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbc978e0a43224da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbc978e0a43224da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbc978e0a43224da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbc978e0a43224da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbc978e0a43224da)]
    fn rust_dbc978e0a43224da(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbc978e0a43224da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbc978e0a43224da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBC978E0A43224DA,
        GROUP_NAME,
        "count_rust_hsla_s_d_d_dbc978e0a43224da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbc978e0a43224da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbc978e0a43224da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbc978e0a43224da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbc978e0a43224da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbc978e0a43224da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbc978e0a43224da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbc978e0a43224da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbc978e0a43224da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbc978e0a43224da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbc978e0a43224da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbc978e0a43224da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbc978e0a43224da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbc978e0a43224da)]
    fn reference_dbc978e0a43224da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbc978e0a43224da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fcce14dc4586926b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FCCE14DC4586926B,
        GROUP_NAME,
        "count_pcre_hsla_s_d_d_fcce14dc4586926b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fcce14dc4586926b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fcce14dc4586926b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fcce14dc4586926b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fcce14dc4586926b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fcce14dc4586926b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fcce14dc4586926b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fcce14dc4586926b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fcce14dc4586926b)]
    #[bench::space_run(args = (8usize), setup = setup_native_fcce14dc4586926b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fcce14dc4586926b)]
    #[bench::alternating(args = (10usize), setup = setup_native_fcce14dc4586926b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fcce14dc4586926b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fcce14dc4586926b)]
    fn native_fcce14dc4586926b(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fcce14dc4586926b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcce14dc4586926b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCCE14DC4586926B,
        GROUP_NAME,
        "count_rust_hsla_s_d_d_fcce14dc4586926b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fcce14dc4586926b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcce14dc4586926b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcce14dc4586926b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcce14dc4586926b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcce14dc4586926b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcce14dc4586926b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcce14dc4586926b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcce14dc4586926b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcce14dc4586926b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcce14dc4586926b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcce14dc4586926b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcce14dc4586926b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcce14dc4586926b)]
    fn rust_fcce14dc4586926b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcce14dc4586926b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcce14dc4586926b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCCE14DC4586926B,
        GROUP_NAME,
        "count_rust_hsla_s_d_d_fcce14dc4586926b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcce14dc4586926b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcce14dc4586926b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcce14dc4586926b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcce14dc4586926b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcce14dc4586926b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcce14dc4586926b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcce14dc4586926b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcce14dc4586926b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcce14dc4586926b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcce14dc4586926b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcce14dc4586926b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcce14dc4586926b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcce14dc4586926b)]
    fn reference_fcce14dc4586926b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcce14dc4586926b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41ae11256412589f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41AE11256412589F,
        GROUP_NAME,
        "count_rust_https_play_w_google_41ae11256412589f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41ae11256412589f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41ae11256412589f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41ae11256412589f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41ae11256412589f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41ae11256412589f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41ae11256412589f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41ae11256412589f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41ae11256412589f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41ae11256412589f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41ae11256412589f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41ae11256412589f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41ae11256412589f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41ae11256412589f)]
    fn rust_41ae11256412589f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41ae11256412589f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41ae11256412589f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41AE11256412589F,
        GROUP_NAME,
        "count_rust_https_play_w_google_41ae11256412589f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41ae11256412589f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41ae11256412589f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41ae11256412589f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41ae11256412589f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41ae11256412589f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41ae11256412589f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41ae11256412589f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41ae11256412589f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41ae11256412589f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41ae11256412589f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41ae11256412589f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41ae11256412589f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41ae11256412589f)]
    fn reference_41ae11256412589f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41ae11256412589f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0cb4b682d86b864f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CB4B682D86B864F,
        GROUP_NAME,
        "count_pcre_https_apache_org_dyn_0cb4b682d86b864f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0cb4b682d86b864f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0cb4b682d86b864f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0cb4b682d86b864f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0cb4b682d86b864f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0cb4b682d86b864f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0cb4b682d86b864f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0cb4b682d86b864f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0cb4b682d86b864f)]
    #[bench::space_run(args = (8usize), setup = setup_native_0cb4b682d86b864f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0cb4b682d86b864f)]
    #[bench::alternating(args = (10usize), setup = setup_native_0cb4b682d86b864f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0cb4b682d86b864f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0cb4b682d86b864f)]
    fn native_0cb4b682d86b864f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0cb4b682d86b864f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0cb4b682d86b864f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CB4B682D86B864F,
        GROUP_NAME,
        "count_rust_https_apache_org_dyn_0cb4b682d86b864f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0cb4b682d86b864f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0cb4b682d86b864f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0cb4b682d86b864f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0cb4b682d86b864f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0cb4b682d86b864f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0cb4b682d86b864f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0cb4b682d86b864f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0cb4b682d86b864f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0cb4b682d86b864f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0cb4b682d86b864f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0cb4b682d86b864f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0cb4b682d86b864f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0cb4b682d86b864f)]
    fn rust_0cb4b682d86b864f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0cb4b682d86b864f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cb4b682d86b864f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CB4B682D86B864F,
        GROUP_NAME,
        "count_rust_https_apache_org_dyn_0cb4b682d86b864f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cb4b682d86b864f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cb4b682d86b864f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cb4b682d86b864f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cb4b682d86b864f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cb4b682d86b864f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cb4b682d86b864f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cb4b682d86b864f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cb4b682d86b864f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cb4b682d86b864f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cb4b682d86b864f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cb4b682d86b864f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cb4b682d86b864f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cb4b682d86b864f)]
    fn reference_0cb4b682d86b864f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cb4b682d86b864f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1cc95b76d7a48e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1CC95B76D7A48E4,
        GROUP_NAME,
        "count_pcre_d_d_d_d_b1cc95b76d7a48e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1cc95b76d7a48e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1cc95b76d7a48e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1cc95b76d7a48e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1cc95b76d7a48e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1cc95b76d7a48e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1cc95b76d7a48e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1cc95b76d7a48e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1cc95b76d7a48e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1cc95b76d7a48e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1cc95b76d7a48e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1cc95b76d7a48e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1cc95b76d7a48e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1cc95b76d7a48e4)]
    fn native_b1cc95b76d7a48e4(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1cc95b76d7a48e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1cc95b76d7a48e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1CC95B76D7A48E4,
        GROUP_NAME,
        "count_rust_d_d_d_d_b1cc95b76d7a48e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1cc95b76d7a48e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1cc95b76d7a48e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1cc95b76d7a48e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1cc95b76d7a48e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1cc95b76d7a48e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1cc95b76d7a48e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1cc95b76d7a48e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1cc95b76d7a48e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1cc95b76d7a48e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1cc95b76d7a48e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1cc95b76d7a48e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1cc95b76d7a48e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1cc95b76d7a48e4)]
    fn rust_b1cc95b76d7a48e4(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1cc95b76d7a48e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1cc95b76d7a48e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1CC95B76D7A48E4,
        GROUP_NAME,
        "count_rust_d_d_d_d_b1cc95b76d7a48e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1cc95b76d7a48e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1cc95b76d7a48e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1cc95b76d7a48e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1cc95b76d7a48e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1cc95b76d7a48e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1cc95b76d7a48e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1cc95b76d7a48e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1cc95b76d7a48e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1cc95b76d7a48e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1cc95b76d7a48e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1cc95b76d7a48e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1cc95b76d7a48e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1cc95b76d7a48e4)]
    fn reference_b1cc95b76d7a48e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1cc95b76d7a48e4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56c09c407fe38e8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56C09C407FE38E8E,
        GROUP_NAME,
        "count_pcre_index_php_56c09c407fe38e8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56c09c407fe38e8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56c09c407fe38e8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56c09c407fe38e8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56c09c407fe38e8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56c09c407fe38e8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56c09c407fe38e8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56c09c407fe38e8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56c09c407fe38e8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_56c09c407fe38e8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56c09c407fe38e8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_56c09c407fe38e8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56c09c407fe38e8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56c09c407fe38e8e)]
    fn native_56c09c407fe38e8e(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56c09c407fe38e8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56c09c407fe38e8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56C09C407FE38E8E,
        GROUP_NAME,
        "count_rust_index_php_56c09c407fe38e8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56c09c407fe38e8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56c09c407fe38e8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56c09c407fe38e8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56c09c407fe38e8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56c09c407fe38e8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56c09c407fe38e8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56c09c407fe38e8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56c09c407fe38e8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56c09c407fe38e8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56c09c407fe38e8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56c09c407fe38e8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56c09c407fe38e8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56c09c407fe38e8e)]
    fn rust_56c09c407fe38e8e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56c09c407fe38e8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56c09c407fe38e8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56C09C407FE38E8E,
        GROUP_NAME,
        "count_rust_index_php_56c09c407fe38e8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56c09c407fe38e8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56c09c407fe38e8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56c09c407fe38e8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56c09c407fe38e8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56c09c407fe38e8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56c09c407fe38e8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56c09c407fe38e8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56c09c407fe38e8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56c09c407fe38e8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56c09c407fe38e8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56c09c407fe38e8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56c09c407fe38e8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56c09c407fe38e8e)]
    fn reference_56c09c407fe38e8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56c09c407fe38e8e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eff7c9eea54804e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFF7C9EEA54804E7,
        GROUP_NAME,
        "count_pcre_ahttps_cran_cloud_r_eff7c9eea54804e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eff7c9eea54804e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eff7c9eea54804e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eff7c9eea54804e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eff7c9eea54804e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eff7c9eea54804e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eff7c9eea54804e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eff7c9eea54804e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eff7c9eea54804e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_eff7c9eea54804e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eff7c9eea54804e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_eff7c9eea54804e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eff7c9eea54804e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eff7c9eea54804e7)]
    fn native_eff7c9eea54804e7(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eff7c9eea54804e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eff7c9eea54804e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFF7C9EEA54804E7,
        GROUP_NAME,
        "count_rust_ahttps_cran_cloud_r_eff7c9eea54804e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eff7c9eea54804e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eff7c9eea54804e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eff7c9eea54804e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eff7c9eea54804e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eff7c9eea54804e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eff7c9eea54804e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eff7c9eea54804e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eff7c9eea54804e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eff7c9eea54804e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eff7c9eea54804e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eff7c9eea54804e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eff7c9eea54804e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eff7c9eea54804e7)]
    fn rust_eff7c9eea54804e7(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eff7c9eea54804e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eff7c9eea54804e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFF7C9EEA54804E7,
        GROUP_NAME,
        "count_rust_ahttps_cran_cloud_r_eff7c9eea54804e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eff7c9eea54804e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eff7c9eea54804e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eff7c9eea54804e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eff7c9eea54804e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eff7c9eea54804e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eff7c9eea54804e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eff7c9eea54804e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eff7c9eea54804e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eff7c9eea54804e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eff7c9eea54804e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eff7c9eea54804e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eff7c9eea54804e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eff7c9eea54804e7)]
    fn reference_eff7c9eea54804e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eff7c9eea54804e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af0e09c7b6a314e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF0E09C7B6A314E5,
        GROUP_NAME,
        "count_rust_a_a_z_a_af0e09c7b6a314e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af0e09c7b6a314e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af0e09c7b6a314e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af0e09c7b6a314e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af0e09c7b6a314e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af0e09c7b6a314e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af0e09c7b6a314e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af0e09c7b6a314e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af0e09c7b6a314e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af0e09c7b6a314e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af0e09c7b6a314e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af0e09c7b6a314e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af0e09c7b6a314e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af0e09c7b6a314e5)]
    fn rust_af0e09c7b6a314e5(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af0e09c7b6a314e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af0e09c7b6a314e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF0E09C7B6A314E5,
        GROUP_NAME,
        "count_rust_a_a_z_a_af0e09c7b6a314e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af0e09c7b6a314e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af0e09c7b6a314e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af0e09c7b6a314e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af0e09c7b6a314e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af0e09c7b6a314e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af0e09c7b6a314e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af0e09c7b6a314e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af0e09c7b6a314e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af0e09c7b6a314e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af0e09c7b6a314e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af0e09c7b6a314e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af0e09c7b6a314e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af0e09c7b6a314e5)]
    fn reference_af0e09c7b6a314e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af0e09c7b6a314e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e57f179ffe5b77dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E57F179FFE5B77DD,
        GROUP_NAME,
        "count_rust_i_b_on_off_e57f179ffe5b77dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e57f179ffe5b77dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e57f179ffe5b77dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e57f179ffe5b77dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e57f179ffe5b77dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e57f179ffe5b77dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e57f179ffe5b77dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e57f179ffe5b77dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e57f179ffe5b77dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e57f179ffe5b77dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e57f179ffe5b77dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e57f179ffe5b77dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e57f179ffe5b77dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e57f179ffe5b77dd)]
    fn rust_e57f179ffe5b77dd(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e57f179ffe5b77dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e57f179ffe5b77dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E57F179FFE5B77DD,
        GROUP_NAME,
        "count_rust_i_b_on_off_e57f179ffe5b77dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e57f179ffe5b77dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e57f179ffe5b77dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e57f179ffe5b77dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e57f179ffe5b77dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e57f179ffe5b77dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e57f179ffe5b77dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e57f179ffe5b77dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e57f179ffe5b77dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e57f179ffe5b77dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e57f179ffe5b77dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e57f179ffe5b77dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e57f179ffe5b77dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e57f179ffe5b77dd)]
    fn reference_e57f179ffe5b77dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e57f179ffe5b77dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8677f20a3f965c74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8677F20A3F965C74,
        GROUP_NAME,
        "count_pcre_i_b_begin_s_8677f20a3f965c74"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8677f20a3f965c74)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8677f20a3f965c74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8677f20a3f965c74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8677f20a3f965c74)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8677f20a3f965c74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8677f20a3f965c74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8677f20a3f965c74)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8677f20a3f965c74)]
    #[bench::space_run(args = (8usize), setup = setup_native_8677f20a3f965c74)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8677f20a3f965c74)]
    #[bench::alternating(args = (10usize), setup = setup_native_8677f20a3f965c74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8677f20a3f965c74)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8677f20a3f965c74)]
    fn native_8677f20a3f965c74(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8677f20a3f965c74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8677f20a3f965c74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8677F20A3F965C74,
        GROUP_NAME,
        "count_rust_i_b_begin_s_8677f20a3f965c74"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8677f20a3f965c74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8677f20a3f965c74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8677f20a3f965c74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8677f20a3f965c74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8677f20a3f965c74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8677f20a3f965c74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8677f20a3f965c74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8677f20a3f965c74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8677f20a3f965c74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8677f20a3f965c74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8677f20a3f965c74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8677f20a3f965c74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8677f20a3f965c74)]
    fn rust_8677f20a3f965c74(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8677f20a3f965c74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8677f20a3f965c74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8677F20A3F965C74,
        GROUP_NAME,
        "count_rust_i_b_begin_s_8677f20a3f965c74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8677f20a3f965c74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8677f20a3f965c74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8677f20a3f965c74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8677f20a3f965c74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8677f20a3f965c74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8677f20a3f965c74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8677f20a3f965c74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8677f20a3f965c74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8677f20a3f965c74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8677f20a3f965c74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8677f20a3f965c74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8677f20a3f965c74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8677f20a3f965c74)]
    fn reference_8677f20a3f965c74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8677f20a3f965c74"
        );
        std::hint::black_box(result)
    }
    fn setup_native_332c9ef2a700f569(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_332C9EF2A700F569,
        GROUP_NAME,
        "count_pcre_i_b_select_s_332c9ef2a700f569"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_332c9ef2a700f569)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_332c9ef2a700f569)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_332c9ef2a700f569)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_332c9ef2a700f569)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_332c9ef2a700f569)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_332c9ef2a700f569)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_332c9ef2a700f569)]
    #[bench::zero_run(args = (7usize), setup = setup_native_332c9ef2a700f569)]
    #[bench::space_run(args = (8usize), setup = setup_native_332c9ef2a700f569)]
    #[bench::newline_run(args = (9usize), setup = setup_native_332c9ef2a700f569)]
    #[bench::alternating(args = (10usize), setup = setup_native_332c9ef2a700f569)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_332c9ef2a700f569)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_332c9ef2a700f569)]
    fn native_332c9ef2a700f569(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_332c9ef2a700f569"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_332c9ef2a700f569(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_332C9EF2A700F569,
        GROUP_NAME,
        "count_rust_i_b_select_s_332c9ef2a700f569"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_332c9ef2a700f569)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_332c9ef2a700f569)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_332c9ef2a700f569)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_332c9ef2a700f569)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_332c9ef2a700f569)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_332c9ef2a700f569)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_332c9ef2a700f569)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_332c9ef2a700f569)]
    #[bench::space_run(args = (8usize), setup = setup_rust_332c9ef2a700f569)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_332c9ef2a700f569)]
    #[bench::alternating(args = (10usize), setup = setup_rust_332c9ef2a700f569)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_332c9ef2a700f569)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_332c9ef2a700f569)]
    fn rust_332c9ef2a700f569(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_332c9ef2a700f569"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_332c9ef2a700f569(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_332C9EF2A700F569,
        GROUP_NAME,
        "count_rust_i_b_select_s_332c9ef2a700f569"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_332c9ef2a700f569)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_332c9ef2a700f569)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_332c9ef2a700f569)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_332c9ef2a700f569)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_332c9ef2a700f569)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_332c9ef2a700f569)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_332c9ef2a700f569)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_332c9ef2a700f569)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_332c9ef2a700f569)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_332c9ef2a700f569)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_332c9ef2a700f569)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_332c9ef2a700f569)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_332c9ef2a700f569)]
    fn reference_332c9ef2a700f569(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_332c9ef2a700f569"
        );
        std::hint::black_box(result)
    }
    fn setup_native_88149d0250081aa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_88149D0250081AA7,
        GROUP_NAME,
        "count_pcre_i_b_primary_foreign_88149d0250081aa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_88149d0250081aa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_88149d0250081aa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_88149d0250081aa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_88149d0250081aa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_88149d0250081aa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_88149d0250081aa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_88149d0250081aa7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_88149d0250081aa7)]
    #[bench::space_run(args = (8usize), setup = setup_native_88149d0250081aa7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_88149d0250081aa7)]
    #[bench::alternating(args = (10usize), setup = setup_native_88149d0250081aa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_88149d0250081aa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_88149d0250081aa7)]
    fn native_88149d0250081aa7(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_88149d0250081aa7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88149d0250081aa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88149D0250081AA7,
        GROUP_NAME,
        "count_rust_i_b_primary_foreign_88149d0250081aa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88149d0250081aa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88149d0250081aa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88149d0250081aa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88149d0250081aa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88149d0250081aa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88149d0250081aa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88149d0250081aa7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88149d0250081aa7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88149d0250081aa7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88149d0250081aa7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88149d0250081aa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88149d0250081aa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88149d0250081aa7)]
    fn rust_88149d0250081aa7(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88149d0250081aa7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88149d0250081aa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88149D0250081AA7,
        GROUP_NAME,
        "count_rust_i_b_primary_foreign_88149d0250081aa7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88149d0250081aa7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88149d0250081aa7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88149d0250081aa7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88149d0250081aa7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88149d0250081aa7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88149d0250081aa7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88149d0250081aa7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88149d0250081aa7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88149d0250081aa7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88149d0250081aa7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88149d0250081aa7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88149d0250081aa7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88149d0250081aa7)]
    fn reference_88149d0250081aa7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88149d0250081aa7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a6e0a711cab2eab1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A6E0A711CAB2EAB1,
        GROUP_NAME,
        "count_pcre_b_ruby_lua_p_a6e0a711cab2eab1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a6e0a711cab2eab1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a6e0a711cab2eab1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a6e0a711cab2eab1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a6e0a711cab2eab1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a6e0a711cab2eab1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a6e0a711cab2eab1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a6e0a711cab2eab1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a6e0a711cab2eab1)]
    #[bench::space_run(args = (8usize), setup = setup_native_a6e0a711cab2eab1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a6e0a711cab2eab1)]
    #[bench::alternating(args = (10usize), setup = setup_native_a6e0a711cab2eab1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a6e0a711cab2eab1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a6e0a711cab2eab1)]
    fn native_a6e0a711cab2eab1(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a6e0a711cab2eab1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6e0a711cab2eab1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6E0A711CAB2EAB1,
        GROUP_NAME,
        "count_rust_b_ruby_lua_p_a6e0a711cab2eab1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6e0a711cab2eab1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6e0a711cab2eab1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6e0a711cab2eab1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6e0a711cab2eab1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6e0a711cab2eab1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6e0a711cab2eab1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6e0a711cab2eab1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6e0a711cab2eab1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6e0a711cab2eab1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6e0a711cab2eab1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6e0a711cab2eab1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6e0a711cab2eab1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6e0a711cab2eab1)]
    fn rust_a6e0a711cab2eab1(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6e0a711cab2eab1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6e0a711cab2eab1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6E0A711CAB2EAB1,
        GROUP_NAME,
        "count_rust_b_ruby_lua_p_a6e0a711cab2eab1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6e0a711cab2eab1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6e0a711cab2eab1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6e0a711cab2eab1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6e0a711cab2eab1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6e0a711cab2eab1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6e0a711cab2eab1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6e0a711cab2eab1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6e0a711cab2eab1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6e0a711cab2eab1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6e0a711cab2eab1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6e0a711cab2eab1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6e0a711cab2eab1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6e0a711cab2eab1)]
    fn reference_a6e0a711cab2eab1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6e0a711cab2eab1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8492124b6869d6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8492124B6869D6D,
        GROUP_NAME,
        "count_pcre_b_w_s_s_b8492124b6869d6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8492124b6869d6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8492124b6869d6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8492124b6869d6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8492124b6869d6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8492124b6869d6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8492124b6869d6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8492124b6869d6d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8492124b6869d6d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8492124b6869d6d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8492124b6869d6d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8492124b6869d6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8492124b6869d6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8492124b6869d6d)]
    fn native_b8492124b6869d6d(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8492124b6869d6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8492124b6869d6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8492124B6869D6D,
        GROUP_NAME,
        "count_rust_b_w_s_s_b8492124b6869d6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8492124b6869d6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8492124b6869d6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8492124b6869d6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8492124b6869d6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8492124b6869d6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8492124b6869d6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8492124b6869d6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8492124b6869d6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8492124b6869d6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8492124b6869d6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8492124b6869d6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8492124b6869d6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8492124b6869d6d)]
    fn rust_b8492124b6869d6d(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8492124b6869d6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8492124b6869d6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8492124B6869D6D,
        GROUP_NAME,
        "count_rust_b_w_s_s_b8492124b6869d6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8492124b6869d6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8492124b6869d6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8492124b6869d6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8492124b6869d6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8492124b6869d6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8492124b6869d6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8492124b6869d6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8492124b6869d6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8492124b6869d6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8492124b6869d6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8492124b6869d6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8492124b6869d6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8492124b6869d6d)]
    fn reference_b8492124b6869d6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8492124b6869d6d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fcf90cd1540b93fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FCF90CD1540B93FB,
        GROUP_NAME,
        "count_pcre_b_d_d_ee_fcf90cd1540b93fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fcf90cd1540b93fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fcf90cd1540b93fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fcf90cd1540b93fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fcf90cd1540b93fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fcf90cd1540b93fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fcf90cd1540b93fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fcf90cd1540b93fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fcf90cd1540b93fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_fcf90cd1540b93fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fcf90cd1540b93fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_fcf90cd1540b93fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fcf90cd1540b93fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fcf90cd1540b93fb)]
    fn native_fcf90cd1540b93fb(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fcf90cd1540b93fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcf90cd1540b93fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCF90CD1540B93FB,
        GROUP_NAME,
        "count_rust_b_d_d_ee_fcf90cd1540b93fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fcf90cd1540b93fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcf90cd1540b93fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcf90cd1540b93fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcf90cd1540b93fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcf90cd1540b93fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcf90cd1540b93fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcf90cd1540b93fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcf90cd1540b93fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcf90cd1540b93fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcf90cd1540b93fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcf90cd1540b93fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcf90cd1540b93fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcf90cd1540b93fb)]
    fn rust_fcf90cd1540b93fb(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcf90cd1540b93fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcf90cd1540b93fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCF90CD1540B93FB,
        GROUP_NAME,
        "count_rust_b_d_d_ee_fcf90cd1540b93fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcf90cd1540b93fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcf90cd1540b93fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcf90cd1540b93fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcf90cd1540b93fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcf90cd1540b93fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcf90cd1540b93fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcf90cd1540b93fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcf90cd1540b93fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcf90cd1540b93fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcf90cd1540b93fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcf90cd1540b93fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcf90cd1540b93fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcf90cd1540b93fb)]
    fn reference_fcf90cd1540b93fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcf90cd1540b93fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32bb5b112f2b795b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32BB5B112F2B795B,
        GROUP_NAME,
        "count_pcre_b_d_d_s_32bb5b112f2b795b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32bb5b112f2b795b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32bb5b112f2b795b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32bb5b112f2b795b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32bb5b112f2b795b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32bb5b112f2b795b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32bb5b112f2b795b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32bb5b112f2b795b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32bb5b112f2b795b)]
    #[bench::space_run(args = (8usize), setup = setup_native_32bb5b112f2b795b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32bb5b112f2b795b)]
    #[bench::alternating(args = (10usize), setup = setup_native_32bb5b112f2b795b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32bb5b112f2b795b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32bb5b112f2b795b)]
    fn native_32bb5b112f2b795b(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32bb5b112f2b795b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32bb5b112f2b795b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32BB5B112F2B795B,
        GROUP_NAME,
        "count_rust_b_d_d_s_32bb5b112f2b795b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32bb5b112f2b795b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32bb5b112f2b795b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32bb5b112f2b795b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32bb5b112f2b795b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32bb5b112f2b795b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32bb5b112f2b795b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32bb5b112f2b795b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32bb5b112f2b795b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32bb5b112f2b795b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32bb5b112f2b795b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32bb5b112f2b795b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32bb5b112f2b795b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32bb5b112f2b795b)]
    fn rust_32bb5b112f2b795b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32bb5b112f2b795b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32bb5b112f2b795b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32BB5B112F2B795B,
        GROUP_NAME,
        "count_rust_b_d_d_s_32bb5b112f2b795b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32bb5b112f2b795b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32bb5b112f2b795b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32bb5b112f2b795b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32bb5b112f2b795b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32bb5b112f2b795b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32bb5b112f2b795b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32bb5b112f2b795b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32bb5b112f2b795b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32bb5b112f2b795b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32bb5b112f2b795b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32bb5b112f2b795b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32bb5b112f2b795b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32bb5b112f2b795b)]
    fn reference_32bb5b112f2b795b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32bb5b112f2b795b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_707a1d7303e33550(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_707A1D7303E33550,
        GROUP_NAME,
        "count_rust_b_d_i_e_707a1d7303e33550"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_707a1d7303e33550)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_707a1d7303e33550)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_707a1d7303e33550)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_707a1d7303e33550)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_707a1d7303e33550)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_707a1d7303e33550)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_707a1d7303e33550)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_707a1d7303e33550)]
    #[bench::space_run(args = (8usize), setup = setup_rust_707a1d7303e33550)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_707a1d7303e33550)]
    #[bench::alternating(args = (10usize), setup = setup_rust_707a1d7303e33550)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_707a1d7303e33550)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_707a1d7303e33550)]
    fn rust_707a1d7303e33550(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_707a1d7303e33550"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_707a1d7303e33550(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_707A1D7303E33550,
        GROUP_NAME,
        "count_rust_b_d_i_e_707a1d7303e33550"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_707a1d7303e33550)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_707a1d7303e33550)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_707a1d7303e33550)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_707a1d7303e33550)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_707a1d7303e33550)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_707a1d7303e33550)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_707a1d7303e33550)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_707a1d7303e33550)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_707a1d7303e33550)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_707a1d7303e33550)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_707a1d7303e33550)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_707a1d7303e33550)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_707a1d7303e33550)]
    fn reference_707a1d7303e33550(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_707a1d7303e33550"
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
                criterion::BenchmarkId::new(RUST_9391FF0DAB2B6E8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9391ff0dab2b6e8a(regime);
                    bencher.iter(|| rust_9391ff0dab2b6e8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9391FF0DAB2B6E8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9391ff0dab2b6e8a(regime);
                    bencher.iter(|| reference_9391ff0dab2b6e8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDF807D91EA3F66D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdf807d91ea3f66d(regime);
                    bencher.iter(|| rust_bdf807d91ea3f66d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDF807D91EA3F66D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdf807d91ea3f66d(regime);
                    bencher.iter(|| reference_bdf807d91ea3f66d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF5D90C5C4C65AC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df5d90c5c4c65ac4(regime);
                    bencher.iter(|| rust_df5d90c5c4c65ac4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF5D90C5C4C65AC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df5d90c5c4c65ac4(regime);
                    bencher.iter(|| reference_df5d90c5c4c65ac4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_835FD0F3FA8B147D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_835fd0f3fa8b147d(regime);
                    bencher.iter(|| native_835fd0f3fa8b147d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_835FD0F3FA8B147D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_835fd0f3fa8b147d(regime);
                    bencher.iter(|| rust_835fd0f3fa8b147d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_835FD0F3FA8B147D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_835fd0f3fa8b147d(regime);
                    bencher.iter(|| reference_835fd0f3fa8b147d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B3A390FB95F9E04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b3a390fb95f9e04(regime);
                    bencher.iter(|| native_8b3a390fb95f9e04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B3A390FB95F9E04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b3a390fb95f9e04(regime);
                    bencher.iter(|| rust_8b3a390fb95f9e04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B3A390FB95F9E04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b3a390fb95f9e04(regime);
                    bencher.iter(|| reference_8b3a390fb95f9e04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AB3640C188B5F034.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ab3640c188b5f034(regime);
                    bencher.iter(|| native_ab3640c188b5f034(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB3640C188B5F034.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab3640c188b5f034(regime);
                    bencher.iter(|| rust_ab3640c188b5f034(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB3640C188B5F034.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab3640c188b5f034(regime);
                    bencher.iter(|| reference_ab3640c188b5f034(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BA94EB299026CA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ba94eb299026ca2(regime);
                    bencher.iter(|| rust_0ba94eb299026ca2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BA94EB299026CA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ba94eb299026ca2(regime);
                    bencher.iter(|| reference_0ba94eb299026ca2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_722EDC971ABB783D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_722edc971abb783d(regime);
                    bencher.iter(|| rust_722edc971abb783d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_722EDC971ABB783D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_722edc971abb783d(regime);
                    bencher.iter(|| reference_722edc971abb783d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA797132A5A81956.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba797132a5a81956(regime);
                    bencher.iter(|| rust_ba797132a5a81956(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA797132A5A81956.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba797132a5a81956(regime);
                    bencher.iter(|| reference_ba797132a5a81956(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA82DD56481C6F25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea82dd56481c6f25(regime);
                    bencher.iter(|| native_ea82dd56481c6f25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA82DD56481C6F25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea82dd56481c6f25(regime);
                    bencher.iter(|| rust_ea82dd56481c6f25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA82DD56481C6F25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea82dd56481c6f25(regime);
                    bencher.iter(|| reference_ea82dd56481c6f25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_773372DEE3D04388.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_773372dee3d04388(regime);
                    bencher.iter(|| native_773372dee3d04388(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_773372DEE3D04388.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_773372dee3d04388(regime);
                    bencher.iter(|| rust_773372dee3d04388(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_773372DEE3D04388.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_773372dee3d04388(regime);
                    bencher.iter(|| reference_773372dee3d04388(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_866CF6BD4F053170.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_866cf6bd4f053170(regime);
                    bencher.iter(|| native_866cf6bd4f053170(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_866CF6BD4F053170.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_866cf6bd4f053170(regime);
                    bencher.iter(|| rust_866cf6bd4f053170(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_866CF6BD4F053170.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_866cf6bd4f053170(regime);
                    bencher.iter(|| reference_866cf6bd4f053170(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80E5336E598BC6CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80e5336e598bc6cc(regime);
                    bencher.iter(|| native_80e5336e598bc6cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80E5336E598BC6CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80e5336e598bc6cc(regime);
                    bencher.iter(|| rust_80e5336e598bc6cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80E5336E598BC6CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80e5336e598bc6cc(regime);
                    bencher.iter(|| reference_80e5336e598bc6cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_178DCA342591CE2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_178dca342591ce2d(regime);
                    bencher.iter(|| native_178dca342591ce2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_178DCA342591CE2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_178dca342591ce2d(regime);
                    bencher.iter(|| rust_178dca342591ce2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_178DCA342591CE2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_178dca342591ce2d(regime);
                    bencher.iter(|| reference_178dca342591ce2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E8364C6710EC716.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e8364c6710ec716(regime);
                    bencher.iter(|| native_6e8364c6710ec716(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E8364C6710EC716.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e8364c6710ec716(regime);
                    bencher.iter(|| rust_6e8364c6710ec716(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E8364C6710EC716.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e8364c6710ec716(regime);
                    bencher.iter(|| reference_6e8364c6710ec716(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DBC978E0A43224DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dbc978e0a43224da(regime);
                    bencher.iter(|| native_dbc978e0a43224da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBC978E0A43224DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbc978e0a43224da(regime);
                    bencher.iter(|| rust_dbc978e0a43224da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBC978E0A43224DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbc978e0a43224da(regime);
                    bencher.iter(|| reference_dbc978e0a43224da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FCCE14DC4586926B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fcce14dc4586926b(regime);
                    bencher.iter(|| native_fcce14dc4586926b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCCE14DC4586926B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcce14dc4586926b(regime);
                    bencher.iter(|| rust_fcce14dc4586926b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCCE14DC4586926B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcce14dc4586926b(regime);
                    bencher.iter(|| reference_fcce14dc4586926b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41AE11256412589F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41ae11256412589f(regime);
                    bencher.iter(|| rust_41ae11256412589f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41AE11256412589F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41ae11256412589f(regime);
                    bencher.iter(|| reference_41ae11256412589f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CB4B682D86B864F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0cb4b682d86b864f(regime);
                    bencher.iter(|| native_0cb4b682d86b864f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CB4B682D86B864F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0cb4b682d86b864f(regime);
                    bencher.iter(|| rust_0cb4b682d86b864f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CB4B682D86B864F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cb4b682d86b864f(regime);
                    bencher.iter(|| reference_0cb4b682d86b864f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1CC95B76D7A48E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1cc95b76d7a48e4(regime);
                    bencher.iter(|| native_b1cc95b76d7a48e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1CC95B76D7A48E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1cc95b76d7a48e4(regime);
                    bencher.iter(|| rust_b1cc95b76d7a48e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1CC95B76D7A48E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1cc95b76d7a48e4(regime);
                    bencher.iter(|| reference_b1cc95b76d7a48e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56C09C407FE38E8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56c09c407fe38e8e(regime);
                    bencher.iter(|| native_56c09c407fe38e8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56C09C407FE38E8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56c09c407fe38e8e(regime);
                    bencher.iter(|| rust_56c09c407fe38e8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56C09C407FE38E8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56c09c407fe38e8e(regime);
                    bencher.iter(|| reference_56c09c407fe38e8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFF7C9EEA54804E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eff7c9eea54804e7(regime);
                    bencher.iter(|| native_eff7c9eea54804e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFF7C9EEA54804E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eff7c9eea54804e7(regime);
                    bencher.iter(|| rust_eff7c9eea54804e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFF7C9EEA54804E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eff7c9eea54804e7(regime);
                    bencher.iter(|| reference_eff7c9eea54804e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF0E09C7B6A314E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af0e09c7b6a314e5(regime);
                    bencher.iter(|| rust_af0e09c7b6a314e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF0E09C7B6A314E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af0e09c7b6a314e5(regime);
                    bencher.iter(|| reference_af0e09c7b6a314e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E57F179FFE5B77DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e57f179ffe5b77dd(regime);
                    bencher.iter(|| rust_e57f179ffe5b77dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E57F179FFE5B77DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e57f179ffe5b77dd(regime);
                    bencher.iter(|| reference_e57f179ffe5b77dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8677F20A3F965C74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8677f20a3f965c74(regime);
                    bencher.iter(|| native_8677f20a3f965c74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8677F20A3F965C74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8677f20a3f965c74(regime);
                    bencher.iter(|| rust_8677f20a3f965c74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8677F20A3F965C74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8677f20a3f965c74(regime);
                    bencher.iter(|| reference_8677f20a3f965c74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_332C9EF2A700F569.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_332c9ef2a700f569(regime);
                    bencher.iter(|| native_332c9ef2a700f569(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_332C9EF2A700F569.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_332c9ef2a700f569(regime);
                    bencher.iter(|| rust_332c9ef2a700f569(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_332C9EF2A700F569.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_332c9ef2a700f569(regime);
                    bencher.iter(|| reference_332c9ef2a700f569(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_88149D0250081AA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_88149d0250081aa7(regime);
                    bencher.iter(|| native_88149d0250081aa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88149D0250081AA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88149d0250081aa7(regime);
                    bencher.iter(|| rust_88149d0250081aa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88149D0250081AA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88149d0250081aa7(regime);
                    bencher.iter(|| reference_88149d0250081aa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A6E0A711CAB2EAB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a6e0a711cab2eab1(regime);
                    bencher.iter(|| native_a6e0a711cab2eab1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6E0A711CAB2EAB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6e0a711cab2eab1(regime);
                    bencher.iter(|| rust_a6e0a711cab2eab1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6E0A711CAB2EAB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6e0a711cab2eab1(regime);
                    bencher.iter(|| reference_a6e0a711cab2eab1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8492124B6869D6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8492124b6869d6d(regime);
                    bencher.iter(|| native_b8492124b6869d6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8492124B6869D6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8492124b6869d6d(regime);
                    bencher.iter(|| rust_b8492124b6869d6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8492124B6869D6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8492124b6869d6d(regime);
                    bencher.iter(|| reference_b8492124b6869d6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FCF90CD1540B93FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fcf90cd1540b93fb(regime);
                    bencher.iter(|| native_fcf90cd1540b93fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCF90CD1540B93FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcf90cd1540b93fb(regime);
                    bencher.iter(|| rust_fcf90cd1540b93fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCF90CD1540B93FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcf90cd1540b93fb(regime);
                    bencher.iter(|| reference_fcf90cd1540b93fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32BB5B112F2B795B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32bb5b112f2b795b(regime);
                    bencher.iter(|| native_32bb5b112f2b795b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32BB5B112F2B795B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32bb5b112f2b795b(regime);
                    bencher.iter(|| rust_32bb5b112f2b795b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32BB5B112F2B795B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32bb5b112f2b795b(regime);
                    bencher.iter(|| reference_32bb5b112f2b795b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_707A1D7303E33550.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_707a1d7303e33550(regime);
                    bencher.iter(|| rust_707a1d7303e33550(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_707A1D7303E33550.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_707a1d7303e33550(regime);
                    bencher.iter(|| reference_707a1d7303e33550(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_9391FF0DAB2B6E8A , REFERENCE_9391FF0DAB2B6E8A , RUST_BDF807D91EA3F66D , REFERENCE_BDF807D91EA3F66D , RUST_DF5D90C5C4C65AC4 , REFERENCE_DF5D90C5C4C65AC4 , NATIVE_835FD0F3FA8B147D , RUST_835FD0F3FA8B147D , REFERENCE_835FD0F3FA8B147D , NATIVE_8B3A390FB95F9E04 , RUST_8B3A390FB95F9E04 , REFERENCE_8B3A390FB95F9E04 , NATIVE_AB3640C188B5F034 , RUST_AB3640C188B5F034 , REFERENCE_AB3640C188B5F034 , RUST_0BA94EB299026CA2 , REFERENCE_0BA94EB299026CA2 , RUST_722EDC971ABB783D , REFERENCE_722EDC971ABB783D , RUST_BA797132A5A81956 , REFERENCE_BA797132A5A81956 , NATIVE_EA82DD56481C6F25 , RUST_EA82DD56481C6F25 , REFERENCE_EA82DD56481C6F25 , NATIVE_773372DEE3D04388 , RUST_773372DEE3D04388 , REFERENCE_773372DEE3D04388 , NATIVE_866CF6BD4F053170 , RUST_866CF6BD4F053170 , REFERENCE_866CF6BD4F053170 , NATIVE_80E5336E598BC6CC , RUST_80E5336E598BC6CC , REFERENCE_80E5336E598BC6CC , NATIVE_178DCA342591CE2D , RUST_178DCA342591CE2D , REFERENCE_178DCA342591CE2D , NATIVE_6E8364C6710EC716 , RUST_6E8364C6710EC716 , REFERENCE_6E8364C6710EC716 , NATIVE_DBC978E0A43224DA , RUST_DBC978E0A43224DA , REFERENCE_DBC978E0A43224DA , NATIVE_FCCE14DC4586926B , RUST_FCCE14DC4586926B , REFERENCE_FCCE14DC4586926B , RUST_41AE11256412589F , REFERENCE_41AE11256412589F , NATIVE_0CB4B682D86B864F , RUST_0CB4B682D86B864F , REFERENCE_0CB4B682D86B864F , NATIVE_B1CC95B76D7A48E4 , RUST_B1CC95B76D7A48E4 , REFERENCE_B1CC95B76D7A48E4 , NATIVE_56C09C407FE38E8E , RUST_56C09C407FE38E8E , REFERENCE_56C09C407FE38E8E , NATIVE_EFF7C9EEA54804E7 , RUST_EFF7C9EEA54804E7 , REFERENCE_EFF7C9EEA54804E7 , RUST_AF0E09C7B6A314E5 , REFERENCE_AF0E09C7B6A314E5 , RUST_E57F179FFE5B77DD , REFERENCE_E57F179FFE5B77DD , NATIVE_8677F20A3F965C74 , RUST_8677F20A3F965C74 , REFERENCE_8677F20A3F965C74 , NATIVE_332C9EF2A700F569 , RUST_332C9EF2A700F569 , REFERENCE_332C9EF2A700F569 , NATIVE_88149D0250081AA7 , RUST_88149D0250081AA7 , REFERENCE_88149D0250081AA7 , NATIVE_A6E0A711CAB2EAB1 , RUST_A6E0A711CAB2EAB1 , REFERENCE_A6E0A711CAB2EAB1 , NATIVE_B8492124B6869D6D , RUST_B8492124B6869D6D , REFERENCE_B8492124B6869D6D , NATIVE_FCF90CD1540B93FB , RUST_FCF90CD1540B93FB , REFERENCE_FCF90CD1540B93FB , NATIVE_32BB5B112F2B795B , RUST_32BB5B112F2B795B , REFERENCE_32BB5B112F2B795B , RUST_707A1D7303E33550 , REFERENCE_707A1D7303E33550] , } , } ,);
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
