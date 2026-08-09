//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_anchored_009";
regexity::regex!(Native0, " (?: [.] swp | [.] bak | ~ ) \\z", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, " (?: [.] swp | [.] bak | ~ ) \\z", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\.(?:tar\\.gz|tar\\.bz2|tar\\.xz|tgz|zip|gem|crate|tar|nupkg)\\z",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\.(?:tar\\.gz|tar\\.bz2|tar\\.xz|tgz|zip|gem|crate|tar|nupkg)\\z",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(?:^|\\\\)[A-Z_][A-Z0-9_]*$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(?:^|\\\\)[A-Z_][A-Z0-9_]*$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(?:^|:)(?:0(?::|$))+", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(?:^|:)(?:0(?::|$))+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(?:^|/)skins/standard/", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(?:^|/)skins/standard/", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(?::80|:443)$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(?::80|:443)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?:; |\\/|^)((?:Transformer (?:Pad|Prime) |Transformer |PadFone[ _]?)[A-Za-z0-9]*)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?:; |\\/|^)((?:Transformer (?:Pad|Prime) |Transformer |PadFone[ _]?)[A-Za-z0-9]*)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(?:Listing|Search|Collection)$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(?:Listing|Search|Collection)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(?:[ \\t\\r\\n]|\\z)+", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(?:[ \\t\\r\\n]|\\z)+", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(\\b[0-9]+)|([0-9]*[.][0-9]*)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(\\b[0-9]+)|([0-9]*[.][0-9]*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(, *$)|(\\\\$)|(\\[ *$)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(, *$)|(\\\\$)|(\\[ *$)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(,)(?:en-securid,)|(?:(^|,)en-securid(,|$))",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(,)(?:en-securid,)|(?:(^|,)en-securid(,|$))",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^([13][a-km-zA-HJ-NP-Z1-9]{25,34})|(bc|tb)1([023456789acdefghjklmnpqrstuvwxyz]{11,71})$",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^([13][a-km-zA-HJ-NP-Z1-9]{25,34})|(bc|tb)1([023456789acdefghjklmnpqrstuvwxyz]{11,71})$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(t(rue)?)|(f(alse)?)$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(t(rue)?)|(f(alse)?)$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\A[lr]\\z|order:|category:|categories:|tags?:|before:|after:|status:|user:|group:|badge:|in:|with:|#|@",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\A[lr]\\z|order:|category:|categories:|tags?:|before:|after:|status:|user:|group:|badge:|in:|with:|#|@",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\A(\\n|\\r)+|(\\n|\\r)+\\z", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\A(\\n|\\r)+|(\\n|\\r)+\\z", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^both|catalog|search|none$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^both|catalog|search|none$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^0|F|FALSE|NO$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^0|F|FALSE|NO$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^1|T|TRUE|YES$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^1|T|TRUE|YES$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\b(Fitter|IP Generation Tool|Design Software|Synthesis)\\b|(?i)\\:",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\b(Fitter|IP Generation Tool|Design Software|Synthesis)\\b|(?i)\\:",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(?:^|/)\\.\\.(?:/|$)|^/|^[A-Za-z]:/|^[A-Za-z][A-Za-z0-9+.\\-]*://",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(?:^|/)\\.\\.(?:/|$)|^/|^[A-Za-z]:/|^[A-Za-z][A-Za-z0-9+.\\-]*://",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "/include/|\\.(c|cc|cpp|h|hpp)$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "/include/|\\.(c|cc|cpp|h|hpp)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "died at|died\\b", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "died at|died\\b", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
static ENTRIES: [support::Entry; 23usize] = [
    support::Entry {
        local: 0usize,
        index: 103usize,
        id: "79dcdc722060dcc5",
        pattern: " (?: [.] swp | [.] bak | ~ ) \\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Utils.pm",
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
        index: 6616usize,
        id: "23a4a62572180b67",
        pattern: "\\.(?:tar\\.gz|tar\\.bz2|tar\\.xz|tgz|zip|gem|crate|tar|nupkg)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 1062usize,
        id: "1d2fe06e13d24e59",
        pattern: "(?:^|\\\\)[A-Z_][A-Z0-9_]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/src/PhpDoc/TypeNodeResolver.php",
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
        index: 1041usize,
        id: "45763a1551f99e46",
        pattern: "(?:^|:)(?:0(?::|$))+",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/Requests/src/Ipv6.php",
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
        index: 1040usize,
        id: "5d5d7d0973e11f97",
        pattern: "(?:^|/)skins/standard/",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Template.pm",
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
        index: 891usize,
        id: "d947425f6b29418a",
        pattern: "(?::80|:443)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/network.php",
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
        index: 894usize,
        id: "6d63afcf3659d745",
        pattern: "(?:; |\\/|^)((?:Transformer (?:Pad|Prime) |Transformer |PadFone[ _]?)[A-Za-z0-9]*)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 912usize,
        id: "5bbf5125f6400b2b",
        pattern: "(?:Listing|Search|Collection)$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/Api/ApiDefinition/Generator/StoreApiGenerator.php",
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
        index: 926usize,
        id: "c07c4e92371d7b96",
        pattern: "(?:[ \\t\\r\\n]|\\z)+",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/config/basic_parser.rb",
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
        index: 2709usize,
        id: "dd974685cb25dfe0",
        pattern: "(\\b[0-9]+)|([0-9]*[.][0-9]*)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/barrettotte/vscode-ibmi-languages/blob/49a32800fb6dc5c6fb89349156e32320f6c978f3/syntaxes/mi.tmLanguage.json",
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
        index: 609usize,
        id: "67f18759f7a492ab",
        pattern: "(, *$)|(\\\\$)|(\\[ *$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/tools/logstash-docgen/lib/logstash/docgen/static_parser.rb",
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
        index: 610usize,
        id: "8eea4fce6721d4f0",
        pattern: "(,)(?:en-securid,)|(?:(^|,)en-securid(,|$))",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Common.php",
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
        index: 9695usize,
        id: "7f828bd85cc93465",
        pattern: "^([13][a-km-zA-HJ-NP-Z1-9]{25,34})|(bc|tb)1([023456789acdefghjklmnpqrstuvwxyz]{11,71})$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/ComplexTypeTool.php",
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
        index: 10263usize,
        id: "89abee4e5aacccc2",
        pattern: "^(t(rue)?)|(f(alse)?)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_config.php",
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
        index: 7170usize,
        id: "1c674ac3d8fa0d1c",
        pattern: "\\A[lr]\\z|order:|category:|categories:|tags?:|before:|after:|status:|user:|group:|badge:|in:|with:|#|@",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 7040usize,
        id: "5bf08d4a1e768cfc",
        pattern: "\\A(\\n|\\r)+|(\\n|\\r)+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/lib/jekyll/tags/highlight.rb",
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
        index: 12406usize,
        id: "5574dcd92f0ab8cd",
        pattern: "^both|catalog|search|none$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 10511usize,
        id: "6a5705c4c3fef94b",
        pattern: "^0|F|FALSE|NO$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Table/Table.php",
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
        index: 10520usize,
        id: "a11afba4d6155475",
        pattern: "^1|T|TRUE|YES$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Table/Table.php",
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
        index: 7631usize,
        id: "7b5566136af31083",
        pattern: "\\b(Fitter|IP Generation Tool|Design Software|Synthesis)\\b|(?i)\\:",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/TerosTechnology/vscode-terosHDL/blob/504877a59819644f9c7ae204fbe88cc5854951e5/syntaxes/log.tmLanguage.json",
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
        index: 1038usize,
        id: "94336e383ed42c51",
        pattern: "(?:^|/)\\.\\.(?:/|$)|^/|^[A-Za-z]:/|^[A-Za-z][A-Za-z0-9+.\\-]*://",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/i18n/PhpMessageSource.php",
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
        index: 3635usize,
        id: "55f3f44400c64170",
        pattern: "/include/|\\.(c|cc|cpp|h|hpp)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/bottle.rb",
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
        index: 13211usize,
        id: "e2a409be5fa4b5b0",
        pattern: "died at|died\\b",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/audit_tests.pl",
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
];
mod measurements {
    use super::*;
    fn setup_rust_79dcdc722060dcc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79DCDC722060DCC5,
        GROUP_NAME,
        "count_rust_swp_bak_z_79dcdc722060dcc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79dcdc722060dcc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79dcdc722060dcc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79dcdc722060dcc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79dcdc722060dcc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79dcdc722060dcc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79dcdc722060dcc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79dcdc722060dcc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79dcdc722060dcc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79dcdc722060dcc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79dcdc722060dcc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79dcdc722060dcc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79dcdc722060dcc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79dcdc722060dcc5)]
    fn rust_79dcdc722060dcc5(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79dcdc722060dcc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79dcdc722060dcc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79DCDC722060DCC5,
        GROUP_NAME,
        "count_rust_swp_bak_z_79dcdc722060dcc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79dcdc722060dcc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79dcdc722060dcc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79dcdc722060dcc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79dcdc722060dcc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79dcdc722060dcc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79dcdc722060dcc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79dcdc722060dcc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79dcdc722060dcc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79dcdc722060dcc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79dcdc722060dcc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79dcdc722060dcc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79dcdc722060dcc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79dcdc722060dcc5)]
    fn reference_79dcdc722060dcc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79dcdc722060dcc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23a4a62572180b67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23A4A62572180B67,
        GROUP_NAME,
        "count_rust_tar_gz_tar_bz2_23a4a62572180b67"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23a4a62572180b67)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23a4a62572180b67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23a4a62572180b67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23a4a62572180b67)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23a4a62572180b67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23a4a62572180b67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23a4a62572180b67)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23a4a62572180b67)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23a4a62572180b67)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23a4a62572180b67)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23a4a62572180b67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23a4a62572180b67)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23a4a62572180b67)]
    fn rust_23a4a62572180b67(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23a4a62572180b67"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23a4a62572180b67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23A4A62572180B67,
        GROUP_NAME,
        "count_rust_tar_gz_tar_bz2_23a4a62572180b67"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23a4a62572180b67)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23a4a62572180b67)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23a4a62572180b67)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23a4a62572180b67)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23a4a62572180b67)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23a4a62572180b67)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23a4a62572180b67)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23a4a62572180b67)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23a4a62572180b67)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23a4a62572180b67)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23a4a62572180b67)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23a4a62572180b67)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23a4a62572180b67)]
    fn reference_23a4a62572180b67(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23a4a62572180b67"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d2fe06e13d24e59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D2FE06E13D24E59,
        GROUP_NAME,
        "count_pcre_a_z_a_z0_1d2fe06e13d24e59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d2fe06e13d24e59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d2fe06e13d24e59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d2fe06e13d24e59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d2fe06e13d24e59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d2fe06e13d24e59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d2fe06e13d24e59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d2fe06e13d24e59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d2fe06e13d24e59)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d2fe06e13d24e59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d2fe06e13d24e59)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d2fe06e13d24e59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d2fe06e13d24e59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d2fe06e13d24e59)]
    fn native_1d2fe06e13d24e59(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d2fe06e13d24e59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d2fe06e13d24e59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D2FE06E13D24E59,
        GROUP_NAME,
        "count_rust_a_z_a_z0_1d2fe06e13d24e59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d2fe06e13d24e59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d2fe06e13d24e59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d2fe06e13d24e59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d2fe06e13d24e59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d2fe06e13d24e59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d2fe06e13d24e59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d2fe06e13d24e59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d2fe06e13d24e59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d2fe06e13d24e59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d2fe06e13d24e59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d2fe06e13d24e59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d2fe06e13d24e59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d2fe06e13d24e59)]
    fn rust_1d2fe06e13d24e59(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d2fe06e13d24e59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d2fe06e13d24e59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D2FE06E13D24E59,
        GROUP_NAME,
        "count_rust_a_z_a_z0_1d2fe06e13d24e59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d2fe06e13d24e59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d2fe06e13d24e59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d2fe06e13d24e59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d2fe06e13d24e59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d2fe06e13d24e59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d2fe06e13d24e59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d2fe06e13d24e59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d2fe06e13d24e59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d2fe06e13d24e59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d2fe06e13d24e59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d2fe06e13d24e59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d2fe06e13d24e59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d2fe06e13d24e59)]
    fn reference_1d2fe06e13d24e59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d2fe06e13d24e59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_45763a1551f99e46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_45763A1551F99E46, GROUP_NAME, "count_pcre_0_45763a1551f99e46")]
    #[bench::empty(args = (0usize), setup = setup_native_45763a1551f99e46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_45763a1551f99e46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_45763a1551f99e46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_45763a1551f99e46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_45763a1551f99e46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_45763a1551f99e46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_45763a1551f99e46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_45763a1551f99e46)]
    #[bench::space_run(args = (8usize), setup = setup_native_45763a1551f99e46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_45763a1551f99e46)]
    #[bench::alternating(args = (10usize), setup = setup_native_45763a1551f99e46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_45763a1551f99e46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_45763a1551f99e46)]
    fn native_45763a1551f99e46(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_45763a1551f99e46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45763a1551f99e46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_45763A1551F99E46, GROUP_NAME, "count_rust_0_45763a1551f99e46")]
    #[bench::empty(args = (0usize), setup = setup_rust_45763a1551f99e46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45763a1551f99e46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45763a1551f99e46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45763a1551f99e46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45763a1551f99e46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45763a1551f99e46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45763a1551f99e46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45763a1551f99e46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45763a1551f99e46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45763a1551f99e46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45763a1551f99e46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45763a1551f99e46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45763a1551f99e46)]
    fn rust_45763a1551f99e46(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45763a1551f99e46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45763a1551f99e46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45763A1551F99E46,
        GROUP_NAME,
        "count_rust_0_45763a1551f99e46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45763a1551f99e46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45763a1551f99e46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45763a1551f99e46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45763a1551f99e46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45763a1551f99e46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45763a1551f99e46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45763a1551f99e46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45763a1551f99e46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45763a1551f99e46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45763a1551f99e46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45763a1551f99e46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45763a1551f99e46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45763a1551f99e46)]
    fn reference_45763a1551f99e46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45763a1551f99e46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d5d7d0973e11f97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D5D7D0973E11F97,
        GROUP_NAME,
        "count_rust_skins_standard_5d5d7d0973e11f97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d5d7d0973e11f97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d5d7d0973e11f97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d5d7d0973e11f97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d5d7d0973e11f97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d5d7d0973e11f97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d5d7d0973e11f97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d5d7d0973e11f97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d5d7d0973e11f97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d5d7d0973e11f97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d5d7d0973e11f97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d5d7d0973e11f97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d5d7d0973e11f97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d5d7d0973e11f97)]
    fn rust_5d5d7d0973e11f97(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d5d7d0973e11f97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d5d7d0973e11f97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D5D7D0973E11F97,
        GROUP_NAME,
        "count_rust_skins_standard_5d5d7d0973e11f97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d5d7d0973e11f97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d5d7d0973e11f97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d5d7d0973e11f97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d5d7d0973e11f97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d5d7d0973e11f97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d5d7d0973e11f97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d5d7d0973e11f97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d5d7d0973e11f97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d5d7d0973e11f97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d5d7d0973e11f97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d5d7d0973e11f97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d5d7d0973e11f97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d5d7d0973e11f97)]
    fn reference_5d5d7d0973e11f97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d5d7d0973e11f97"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d947425f6b29418a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D947425F6B29418A,
        GROUP_NAME,
        "count_pcre_80_443_d947425f6b29418a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d947425f6b29418a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d947425f6b29418a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d947425f6b29418a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d947425f6b29418a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d947425f6b29418a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d947425f6b29418a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d947425f6b29418a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d947425f6b29418a)]
    #[bench::space_run(args = (8usize), setup = setup_native_d947425f6b29418a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d947425f6b29418a)]
    #[bench::alternating(args = (10usize), setup = setup_native_d947425f6b29418a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d947425f6b29418a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d947425f6b29418a)]
    fn native_d947425f6b29418a(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d947425f6b29418a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d947425f6b29418a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D947425F6B29418A,
        GROUP_NAME,
        "count_rust_80_443_d947425f6b29418a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d947425f6b29418a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d947425f6b29418a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d947425f6b29418a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d947425f6b29418a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d947425f6b29418a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d947425f6b29418a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d947425f6b29418a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d947425f6b29418a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d947425f6b29418a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d947425f6b29418a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d947425f6b29418a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d947425f6b29418a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d947425f6b29418a)]
    fn rust_d947425f6b29418a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d947425f6b29418a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d947425f6b29418a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D947425F6B29418A,
        GROUP_NAME,
        "count_rust_80_443_d947425f6b29418a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d947425f6b29418a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d947425f6b29418a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d947425f6b29418a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d947425f6b29418a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d947425f6b29418a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d947425f6b29418a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d947425f6b29418a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d947425f6b29418a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d947425f6b29418a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d947425f6b29418a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d947425f6b29418a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d947425f6b29418a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d947425f6b29418a)]
    fn reference_d947425f6b29418a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d947425f6b29418a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d63afcf3659d745(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D63AFCF3659D745,
        GROUP_NAME,
        "count_pcre_transformer_pad_prime_transf_6d63afcf3659d745"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d63afcf3659d745)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d63afcf3659d745)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d63afcf3659d745)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d63afcf3659d745)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d63afcf3659d745)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d63afcf3659d745)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d63afcf3659d745)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d63afcf3659d745)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d63afcf3659d745)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d63afcf3659d745)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d63afcf3659d745)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d63afcf3659d745)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d63afcf3659d745)]
    fn native_6d63afcf3659d745(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d63afcf3659d745"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d63afcf3659d745(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D63AFCF3659D745,
        GROUP_NAME,
        "count_rust_transformer_pad_prime_transf_6d63afcf3659d745"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d63afcf3659d745)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d63afcf3659d745)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d63afcf3659d745)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d63afcf3659d745)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d63afcf3659d745)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d63afcf3659d745)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d63afcf3659d745)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d63afcf3659d745)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d63afcf3659d745)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d63afcf3659d745)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d63afcf3659d745)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d63afcf3659d745)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d63afcf3659d745)]
    fn rust_6d63afcf3659d745(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d63afcf3659d745"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d63afcf3659d745(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D63AFCF3659D745,
        GROUP_NAME,
        "count_rust_transformer_pad_prime_transf_6d63afcf3659d745"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d63afcf3659d745)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d63afcf3659d745)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d63afcf3659d745)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d63afcf3659d745)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d63afcf3659d745)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d63afcf3659d745)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d63afcf3659d745)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d63afcf3659d745)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d63afcf3659d745)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d63afcf3659d745)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d63afcf3659d745)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d63afcf3659d745)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d63afcf3659d745)]
    fn reference_6d63afcf3659d745(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d63afcf3659d745"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5bbf5125f6400b2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5BBF5125F6400B2B,
        GROUP_NAME,
        "count_pcre_listing_search_collection_5bbf5125f6400b2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5bbf5125f6400b2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5bbf5125f6400b2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5bbf5125f6400b2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5bbf5125f6400b2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5bbf5125f6400b2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5bbf5125f6400b2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5bbf5125f6400b2b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5bbf5125f6400b2b)]
    #[bench::space_run(args = (8usize), setup = setup_native_5bbf5125f6400b2b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5bbf5125f6400b2b)]
    #[bench::alternating(args = (10usize), setup = setup_native_5bbf5125f6400b2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5bbf5125f6400b2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5bbf5125f6400b2b)]
    fn native_5bbf5125f6400b2b(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5bbf5125f6400b2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5bbf5125f6400b2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BBF5125F6400B2B,
        GROUP_NAME,
        "count_rust_listing_search_collection_5bbf5125f6400b2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5bbf5125f6400b2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bbf5125f6400b2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bbf5125f6400b2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bbf5125f6400b2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bbf5125f6400b2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bbf5125f6400b2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bbf5125f6400b2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bbf5125f6400b2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bbf5125f6400b2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bbf5125f6400b2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bbf5125f6400b2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bbf5125f6400b2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bbf5125f6400b2b)]
    fn rust_5bbf5125f6400b2b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bbf5125f6400b2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bbf5125f6400b2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BBF5125F6400B2B,
        GROUP_NAME,
        "count_rust_listing_search_collection_5bbf5125f6400b2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bbf5125f6400b2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bbf5125f6400b2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bbf5125f6400b2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bbf5125f6400b2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bbf5125f6400b2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bbf5125f6400b2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bbf5125f6400b2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bbf5125f6400b2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bbf5125f6400b2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bbf5125f6400b2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bbf5125f6400b2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bbf5125f6400b2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bbf5125f6400b2b)]
    fn reference_5bbf5125f6400b2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bbf5125f6400b2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c07c4e92371d7b96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C07C4E92371D7B96,
        GROUP_NAME,
        "count_rust_t_r_n_z_c07c4e92371d7b96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c07c4e92371d7b96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c07c4e92371d7b96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c07c4e92371d7b96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c07c4e92371d7b96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c07c4e92371d7b96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c07c4e92371d7b96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c07c4e92371d7b96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c07c4e92371d7b96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c07c4e92371d7b96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c07c4e92371d7b96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c07c4e92371d7b96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c07c4e92371d7b96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c07c4e92371d7b96)]
    fn rust_c07c4e92371d7b96(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c07c4e92371d7b96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c07c4e92371d7b96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C07C4E92371D7B96,
        GROUP_NAME,
        "count_rust_t_r_n_z_c07c4e92371d7b96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c07c4e92371d7b96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c07c4e92371d7b96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c07c4e92371d7b96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c07c4e92371d7b96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c07c4e92371d7b96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c07c4e92371d7b96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c07c4e92371d7b96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c07c4e92371d7b96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c07c4e92371d7b96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c07c4e92371d7b96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c07c4e92371d7b96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c07c4e92371d7b96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c07c4e92371d7b96)]
    fn reference_c07c4e92371d7b96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c07c4e92371d7b96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd974685cb25dfe0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD974685CB25DFE0,
        GROUP_NAME,
        "count_rust_b_0_9_0_dd974685cb25dfe0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd974685cb25dfe0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd974685cb25dfe0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd974685cb25dfe0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd974685cb25dfe0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd974685cb25dfe0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd974685cb25dfe0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd974685cb25dfe0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd974685cb25dfe0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd974685cb25dfe0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd974685cb25dfe0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd974685cb25dfe0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd974685cb25dfe0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd974685cb25dfe0)]
    fn rust_dd974685cb25dfe0(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd974685cb25dfe0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd974685cb25dfe0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD974685CB25DFE0,
        GROUP_NAME,
        "count_rust_b_0_9_0_dd974685cb25dfe0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd974685cb25dfe0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd974685cb25dfe0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd974685cb25dfe0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd974685cb25dfe0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd974685cb25dfe0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd974685cb25dfe0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd974685cb25dfe0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd974685cb25dfe0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd974685cb25dfe0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd974685cb25dfe0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd974685cb25dfe0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd974685cb25dfe0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd974685cb25dfe0)]
    fn reference_dd974685cb25dfe0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd974685cb25dfe0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67f18759f7a492ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67F18759F7A492AB,
        GROUP_NAME,
        "count_pcre_pattern_67f18759f7a492ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67f18759f7a492ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67f18759f7a492ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67f18759f7a492ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67f18759f7a492ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67f18759f7a492ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67f18759f7a492ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67f18759f7a492ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67f18759f7a492ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_67f18759f7a492ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67f18759f7a492ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_67f18759f7a492ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67f18759f7a492ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67f18759f7a492ab)]
    fn native_67f18759f7a492ab(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67f18759f7a492ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67f18759f7a492ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67F18759F7A492AB,
        GROUP_NAME,
        "count_rust_pattern_67f18759f7a492ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67f18759f7a492ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67f18759f7a492ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67f18759f7a492ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67f18759f7a492ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67f18759f7a492ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67f18759f7a492ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67f18759f7a492ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67f18759f7a492ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67f18759f7a492ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67f18759f7a492ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67f18759f7a492ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67f18759f7a492ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67f18759f7a492ab)]
    fn rust_67f18759f7a492ab(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67f18759f7a492ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67f18759f7a492ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67F18759F7A492AB,
        GROUP_NAME,
        "count_rust_pattern_67f18759f7a492ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67f18759f7a492ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67f18759f7a492ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67f18759f7a492ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67f18759f7a492ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67f18759f7a492ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67f18759f7a492ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67f18759f7a492ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67f18759f7a492ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67f18759f7a492ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67f18759f7a492ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67f18759f7a492ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67f18759f7a492ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67f18759f7a492ab)]
    fn reference_67f18759f7a492ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67f18759f7a492ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8eea4fce6721d4f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8EEA4FCE6721D4F0,
        GROUP_NAME,
        "count_pcre_en_securid_en_securid_8eea4fce6721d4f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8eea4fce6721d4f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8eea4fce6721d4f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8eea4fce6721d4f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8eea4fce6721d4f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8eea4fce6721d4f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8eea4fce6721d4f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8eea4fce6721d4f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8eea4fce6721d4f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_8eea4fce6721d4f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8eea4fce6721d4f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_8eea4fce6721d4f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8eea4fce6721d4f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8eea4fce6721d4f0)]
    fn native_8eea4fce6721d4f0(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8eea4fce6721d4f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8eea4fce6721d4f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8EEA4FCE6721D4F0,
        GROUP_NAME,
        "count_rust_en_securid_en_securid_8eea4fce6721d4f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8eea4fce6721d4f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8eea4fce6721d4f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8eea4fce6721d4f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8eea4fce6721d4f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8eea4fce6721d4f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8eea4fce6721d4f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8eea4fce6721d4f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8eea4fce6721d4f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8eea4fce6721d4f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8eea4fce6721d4f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8eea4fce6721d4f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8eea4fce6721d4f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8eea4fce6721d4f0)]
    fn rust_8eea4fce6721d4f0(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8eea4fce6721d4f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8eea4fce6721d4f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EEA4FCE6721D4F0,
        GROUP_NAME,
        "count_rust_en_securid_en_securid_8eea4fce6721d4f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8eea4fce6721d4f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8eea4fce6721d4f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8eea4fce6721d4f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8eea4fce6721d4f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8eea4fce6721d4f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8eea4fce6721d4f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8eea4fce6721d4f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8eea4fce6721d4f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8eea4fce6721d4f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8eea4fce6721d4f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8eea4fce6721d4f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8eea4fce6721d4f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8eea4fce6721d4f0)]
    fn reference_8eea4fce6721d4f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8eea4fce6721d4f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f828bd85cc93465(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F828BD85CC93465,
        GROUP_NAME,
        "count_pcre_13_a_km_za_7f828bd85cc93465"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f828bd85cc93465)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f828bd85cc93465)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f828bd85cc93465)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f828bd85cc93465)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f828bd85cc93465)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f828bd85cc93465)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f828bd85cc93465)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f828bd85cc93465)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f828bd85cc93465)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f828bd85cc93465)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f828bd85cc93465)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f828bd85cc93465)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f828bd85cc93465)]
    fn native_7f828bd85cc93465(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f828bd85cc93465"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f828bd85cc93465(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F828BD85CC93465,
        GROUP_NAME,
        "count_rust_13_a_km_za_7f828bd85cc93465"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f828bd85cc93465)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f828bd85cc93465)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f828bd85cc93465)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f828bd85cc93465)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f828bd85cc93465)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f828bd85cc93465)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f828bd85cc93465)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f828bd85cc93465)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f828bd85cc93465)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f828bd85cc93465)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f828bd85cc93465)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f828bd85cc93465)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f828bd85cc93465)]
    fn rust_7f828bd85cc93465(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f828bd85cc93465"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f828bd85cc93465(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F828BD85CC93465,
        GROUP_NAME,
        "count_rust_13_a_km_za_7f828bd85cc93465"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f828bd85cc93465)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f828bd85cc93465)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f828bd85cc93465)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f828bd85cc93465)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f828bd85cc93465)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f828bd85cc93465)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f828bd85cc93465)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f828bd85cc93465)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f828bd85cc93465)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f828bd85cc93465)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f828bd85cc93465)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f828bd85cc93465)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f828bd85cc93465)]
    fn reference_7f828bd85cc93465(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f828bd85cc93465"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89abee4e5aacccc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89ABEE4E5AACCCC2,
        GROUP_NAME,
        "count_pcre_t_rue_f_alse_89abee4e5aacccc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89abee4e5aacccc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89abee4e5aacccc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89abee4e5aacccc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89abee4e5aacccc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89abee4e5aacccc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89abee4e5aacccc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89abee4e5aacccc2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89abee4e5aacccc2)]
    #[bench::space_run(args = (8usize), setup = setup_native_89abee4e5aacccc2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89abee4e5aacccc2)]
    #[bench::alternating(args = (10usize), setup = setup_native_89abee4e5aacccc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89abee4e5aacccc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89abee4e5aacccc2)]
    fn native_89abee4e5aacccc2(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89abee4e5aacccc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89abee4e5aacccc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89ABEE4E5AACCCC2,
        GROUP_NAME,
        "count_rust_t_rue_f_alse_89abee4e5aacccc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89abee4e5aacccc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89abee4e5aacccc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89abee4e5aacccc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89abee4e5aacccc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89abee4e5aacccc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89abee4e5aacccc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89abee4e5aacccc2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89abee4e5aacccc2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89abee4e5aacccc2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89abee4e5aacccc2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89abee4e5aacccc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89abee4e5aacccc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89abee4e5aacccc2)]
    fn rust_89abee4e5aacccc2(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89abee4e5aacccc2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89abee4e5aacccc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89ABEE4E5AACCCC2,
        GROUP_NAME,
        "count_rust_t_rue_f_alse_89abee4e5aacccc2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89abee4e5aacccc2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89abee4e5aacccc2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89abee4e5aacccc2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89abee4e5aacccc2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89abee4e5aacccc2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89abee4e5aacccc2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89abee4e5aacccc2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89abee4e5aacccc2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89abee4e5aacccc2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89abee4e5aacccc2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89abee4e5aacccc2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89abee4e5aacccc2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89abee4e5aacccc2)]
    fn reference_89abee4e5aacccc2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89abee4e5aacccc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c674ac3d8fa0d1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C674AC3D8FA0D1C,
        GROUP_NAME,
        "count_rust_a_lr_z_order_1c674ac3d8fa0d1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c674ac3d8fa0d1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c674ac3d8fa0d1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c674ac3d8fa0d1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c674ac3d8fa0d1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c674ac3d8fa0d1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c674ac3d8fa0d1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c674ac3d8fa0d1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c674ac3d8fa0d1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c674ac3d8fa0d1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c674ac3d8fa0d1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c674ac3d8fa0d1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c674ac3d8fa0d1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c674ac3d8fa0d1c)]
    fn rust_1c674ac3d8fa0d1c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c674ac3d8fa0d1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c674ac3d8fa0d1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C674AC3D8FA0D1C,
        GROUP_NAME,
        "count_rust_a_lr_z_order_1c674ac3d8fa0d1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c674ac3d8fa0d1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c674ac3d8fa0d1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c674ac3d8fa0d1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c674ac3d8fa0d1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c674ac3d8fa0d1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c674ac3d8fa0d1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c674ac3d8fa0d1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c674ac3d8fa0d1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c674ac3d8fa0d1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c674ac3d8fa0d1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c674ac3d8fa0d1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c674ac3d8fa0d1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c674ac3d8fa0d1c)]
    fn reference_1c674ac3d8fa0d1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c674ac3d8fa0d1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5bf08d4a1e768cfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BF08D4A1E768CFC,
        GROUP_NAME,
        "count_rust_a_n_r_n_5bf08d4a1e768cfc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5bf08d4a1e768cfc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bf08d4a1e768cfc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bf08d4a1e768cfc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bf08d4a1e768cfc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bf08d4a1e768cfc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bf08d4a1e768cfc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bf08d4a1e768cfc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bf08d4a1e768cfc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bf08d4a1e768cfc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bf08d4a1e768cfc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bf08d4a1e768cfc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bf08d4a1e768cfc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bf08d4a1e768cfc)]
    fn rust_5bf08d4a1e768cfc(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bf08d4a1e768cfc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bf08d4a1e768cfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BF08D4A1E768CFC,
        GROUP_NAME,
        "count_rust_a_n_r_n_5bf08d4a1e768cfc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bf08d4a1e768cfc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bf08d4a1e768cfc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bf08d4a1e768cfc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bf08d4a1e768cfc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bf08d4a1e768cfc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bf08d4a1e768cfc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bf08d4a1e768cfc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bf08d4a1e768cfc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bf08d4a1e768cfc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bf08d4a1e768cfc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bf08d4a1e768cfc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bf08d4a1e768cfc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bf08d4a1e768cfc)]
    fn reference_5bf08d4a1e768cfc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bf08d4a1e768cfc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5574dcd92f0ab8cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5574DCD92F0AB8CD,
        GROUP_NAME,
        "count_pcre_both_catalog_search_none_5574dcd92f0ab8cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5574dcd92f0ab8cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5574dcd92f0ab8cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5574dcd92f0ab8cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5574dcd92f0ab8cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5574dcd92f0ab8cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5574dcd92f0ab8cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5574dcd92f0ab8cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5574dcd92f0ab8cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_5574dcd92f0ab8cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5574dcd92f0ab8cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_5574dcd92f0ab8cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5574dcd92f0ab8cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5574dcd92f0ab8cd)]
    fn native_5574dcd92f0ab8cd(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5574dcd92f0ab8cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5574dcd92f0ab8cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5574DCD92F0AB8CD,
        GROUP_NAME,
        "count_rust_both_catalog_search_none_5574dcd92f0ab8cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5574dcd92f0ab8cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5574dcd92f0ab8cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5574dcd92f0ab8cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5574dcd92f0ab8cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5574dcd92f0ab8cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5574dcd92f0ab8cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5574dcd92f0ab8cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5574dcd92f0ab8cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5574dcd92f0ab8cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5574dcd92f0ab8cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5574dcd92f0ab8cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5574dcd92f0ab8cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5574dcd92f0ab8cd)]
    fn rust_5574dcd92f0ab8cd(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5574dcd92f0ab8cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5574dcd92f0ab8cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5574DCD92F0AB8CD,
        GROUP_NAME,
        "count_rust_both_catalog_search_none_5574dcd92f0ab8cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5574dcd92f0ab8cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5574dcd92f0ab8cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5574dcd92f0ab8cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5574dcd92f0ab8cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5574dcd92f0ab8cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5574dcd92f0ab8cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5574dcd92f0ab8cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5574dcd92f0ab8cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5574dcd92f0ab8cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5574dcd92f0ab8cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5574dcd92f0ab8cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5574dcd92f0ab8cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5574dcd92f0ab8cd)]
    fn reference_5574dcd92f0ab8cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5574dcd92f0ab8cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a5705c4c3fef94b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A5705C4C3FEF94B,
        GROUP_NAME,
        "count_pcre_0_f_false_no_6a5705c4c3fef94b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a5705c4c3fef94b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a5705c4c3fef94b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a5705c4c3fef94b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a5705c4c3fef94b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a5705c4c3fef94b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a5705c4c3fef94b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a5705c4c3fef94b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a5705c4c3fef94b)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a5705c4c3fef94b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a5705c4c3fef94b)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a5705c4c3fef94b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a5705c4c3fef94b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a5705c4c3fef94b)]
    fn native_6a5705c4c3fef94b(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a5705c4c3fef94b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a5705c4c3fef94b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A5705C4C3FEF94B,
        GROUP_NAME,
        "count_rust_0_f_false_no_6a5705c4c3fef94b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a5705c4c3fef94b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a5705c4c3fef94b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a5705c4c3fef94b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a5705c4c3fef94b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a5705c4c3fef94b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a5705c4c3fef94b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a5705c4c3fef94b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a5705c4c3fef94b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a5705c4c3fef94b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a5705c4c3fef94b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a5705c4c3fef94b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a5705c4c3fef94b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a5705c4c3fef94b)]
    fn rust_6a5705c4c3fef94b(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a5705c4c3fef94b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a5705c4c3fef94b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A5705C4C3FEF94B,
        GROUP_NAME,
        "count_rust_0_f_false_no_6a5705c4c3fef94b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a5705c4c3fef94b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a5705c4c3fef94b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a5705c4c3fef94b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a5705c4c3fef94b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a5705c4c3fef94b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a5705c4c3fef94b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a5705c4c3fef94b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a5705c4c3fef94b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a5705c4c3fef94b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a5705c4c3fef94b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a5705c4c3fef94b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a5705c4c3fef94b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a5705c4c3fef94b)]
    fn reference_6a5705c4c3fef94b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a5705c4c3fef94b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a11afba4d6155475(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A11AFBA4D6155475,
        GROUP_NAME,
        "count_pcre_1_t_true_yes_a11afba4d6155475"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a11afba4d6155475)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a11afba4d6155475)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a11afba4d6155475)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a11afba4d6155475)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a11afba4d6155475)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a11afba4d6155475)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a11afba4d6155475)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a11afba4d6155475)]
    #[bench::space_run(args = (8usize), setup = setup_native_a11afba4d6155475)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a11afba4d6155475)]
    #[bench::alternating(args = (10usize), setup = setup_native_a11afba4d6155475)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a11afba4d6155475)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a11afba4d6155475)]
    fn native_a11afba4d6155475(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a11afba4d6155475"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a11afba4d6155475(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A11AFBA4D6155475,
        GROUP_NAME,
        "count_rust_1_t_true_yes_a11afba4d6155475"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a11afba4d6155475)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a11afba4d6155475)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a11afba4d6155475)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a11afba4d6155475)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a11afba4d6155475)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a11afba4d6155475)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a11afba4d6155475)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a11afba4d6155475)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a11afba4d6155475)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a11afba4d6155475)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a11afba4d6155475)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a11afba4d6155475)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a11afba4d6155475)]
    fn rust_a11afba4d6155475(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a11afba4d6155475"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a11afba4d6155475(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A11AFBA4D6155475,
        GROUP_NAME,
        "count_rust_1_t_true_yes_a11afba4d6155475"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a11afba4d6155475)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a11afba4d6155475)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a11afba4d6155475)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a11afba4d6155475)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a11afba4d6155475)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a11afba4d6155475)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a11afba4d6155475)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a11afba4d6155475)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a11afba4d6155475)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a11afba4d6155475)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a11afba4d6155475)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a11afba4d6155475)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a11afba4d6155475)]
    fn reference_a11afba4d6155475(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a11afba4d6155475"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b5566136af31083(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B5566136AF31083,
        GROUP_NAME,
        "count_pcre_b_fitter_ip_generation_7b5566136af31083"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b5566136af31083)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b5566136af31083)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b5566136af31083)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b5566136af31083)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b5566136af31083)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b5566136af31083)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b5566136af31083)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b5566136af31083)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b5566136af31083)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b5566136af31083)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b5566136af31083)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b5566136af31083)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b5566136af31083)]
    fn native_7b5566136af31083(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b5566136af31083"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b5566136af31083(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B5566136AF31083,
        GROUP_NAME,
        "count_rust_b_fitter_ip_generation_7b5566136af31083"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b5566136af31083)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b5566136af31083)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b5566136af31083)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b5566136af31083)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b5566136af31083)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b5566136af31083)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b5566136af31083)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b5566136af31083)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b5566136af31083)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b5566136af31083)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b5566136af31083)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b5566136af31083)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b5566136af31083)]
    fn rust_7b5566136af31083(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b5566136af31083"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b5566136af31083(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B5566136AF31083,
        GROUP_NAME,
        "count_rust_b_fitter_ip_generation_7b5566136af31083"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b5566136af31083)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b5566136af31083)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b5566136af31083)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b5566136af31083)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b5566136af31083)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b5566136af31083)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b5566136af31083)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b5566136af31083)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b5566136af31083)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b5566136af31083)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b5566136af31083)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b5566136af31083)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b5566136af31083)]
    fn reference_7b5566136af31083(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b5566136af31083"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94336e383ed42c51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94336E383ED42C51,
        GROUP_NAME,
        "count_pcre_a_za_z_a_94336e383ed42c51"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94336e383ed42c51)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94336e383ed42c51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94336e383ed42c51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94336e383ed42c51)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94336e383ed42c51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94336e383ed42c51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94336e383ed42c51)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94336e383ed42c51)]
    #[bench::space_run(args = (8usize), setup = setup_native_94336e383ed42c51)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94336e383ed42c51)]
    #[bench::alternating(args = (10usize), setup = setup_native_94336e383ed42c51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94336e383ed42c51)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94336e383ed42c51)]
    fn native_94336e383ed42c51(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94336e383ed42c51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94336e383ed42c51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94336E383ED42C51,
        GROUP_NAME,
        "count_rust_a_za_z_a_94336e383ed42c51"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94336e383ed42c51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94336e383ed42c51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94336e383ed42c51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94336e383ed42c51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94336e383ed42c51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94336e383ed42c51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94336e383ed42c51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94336e383ed42c51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94336e383ed42c51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94336e383ed42c51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94336e383ed42c51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94336e383ed42c51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94336e383ed42c51)]
    fn rust_94336e383ed42c51(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94336e383ed42c51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94336e383ed42c51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94336E383ED42C51,
        GROUP_NAME,
        "count_rust_a_za_z_a_94336e383ed42c51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94336e383ed42c51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94336e383ed42c51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94336e383ed42c51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94336e383ed42c51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94336e383ed42c51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94336e383ed42c51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94336e383ed42c51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94336e383ed42c51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94336e383ed42c51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94336e383ed42c51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94336e383ed42c51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94336e383ed42c51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94336e383ed42c51)]
    fn reference_94336e383ed42c51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94336e383ed42c51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55f3f44400c64170(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55F3F44400C64170,
        GROUP_NAME,
        "count_pcre_include_c_cc_cpp_55f3f44400c64170"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55f3f44400c64170)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55f3f44400c64170)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55f3f44400c64170)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55f3f44400c64170)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55f3f44400c64170)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55f3f44400c64170)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55f3f44400c64170)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55f3f44400c64170)]
    #[bench::space_run(args = (8usize), setup = setup_native_55f3f44400c64170)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55f3f44400c64170)]
    #[bench::alternating(args = (10usize), setup = setup_native_55f3f44400c64170)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55f3f44400c64170)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55f3f44400c64170)]
    fn native_55f3f44400c64170(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55f3f44400c64170"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55f3f44400c64170(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55F3F44400C64170,
        GROUP_NAME,
        "count_rust_include_c_cc_cpp_55f3f44400c64170"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55f3f44400c64170)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55f3f44400c64170)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55f3f44400c64170)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55f3f44400c64170)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55f3f44400c64170)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55f3f44400c64170)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55f3f44400c64170)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55f3f44400c64170)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55f3f44400c64170)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55f3f44400c64170)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55f3f44400c64170)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55f3f44400c64170)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55f3f44400c64170)]
    fn rust_55f3f44400c64170(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55f3f44400c64170"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55f3f44400c64170(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55F3F44400C64170,
        GROUP_NAME,
        "count_rust_include_c_cc_cpp_55f3f44400c64170"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55f3f44400c64170)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55f3f44400c64170)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55f3f44400c64170)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55f3f44400c64170)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55f3f44400c64170)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55f3f44400c64170)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55f3f44400c64170)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55f3f44400c64170)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55f3f44400c64170)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55f3f44400c64170)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55f3f44400c64170)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55f3f44400c64170)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55f3f44400c64170)]
    fn reference_55f3f44400c64170(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55f3f44400c64170"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2a409be5fa4b5b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2A409BE5FA4B5B0,
        GROUP_NAME,
        "count_rust_died_at_died_b_e2a409be5fa4b5b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2a409be5fa4b5b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2a409be5fa4b5b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2a409be5fa4b5b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2a409be5fa4b5b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2a409be5fa4b5b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2a409be5fa4b5b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2a409be5fa4b5b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2a409be5fa4b5b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2a409be5fa4b5b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2a409be5fa4b5b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2a409be5fa4b5b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2a409be5fa4b5b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2a409be5fa4b5b0)]
    fn rust_e2a409be5fa4b5b0(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2a409be5fa4b5b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2a409be5fa4b5b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2A409BE5FA4B5B0,
        GROUP_NAME,
        "count_rust_died_at_died_b_e2a409be5fa4b5b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2a409be5fa4b5b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2a409be5fa4b5b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2a409be5fa4b5b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2a409be5fa4b5b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2a409be5fa4b5b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2a409be5fa4b5b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2a409be5fa4b5b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2a409be5fa4b5b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2a409be5fa4b5b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2a409be5fa4b5b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2a409be5fa4b5b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2a409be5fa4b5b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2a409be5fa4b5b0)]
    fn reference_e2a409be5fa4b5b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2a409be5fa4b5b0"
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
                criterion::BenchmarkId::new(RUST_79DCDC722060DCC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79dcdc722060dcc5(regime);
                    bencher.iter(|| rust_79dcdc722060dcc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79DCDC722060DCC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79dcdc722060dcc5(regime);
                    bencher.iter(|| reference_79dcdc722060dcc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23A4A62572180B67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23a4a62572180b67(regime);
                    bencher.iter(|| rust_23a4a62572180b67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23A4A62572180B67.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23a4a62572180b67(regime);
                    bencher.iter(|| reference_23a4a62572180b67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D2FE06E13D24E59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d2fe06e13d24e59(regime);
                    bencher.iter(|| native_1d2fe06e13d24e59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D2FE06E13D24E59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d2fe06e13d24e59(regime);
                    bencher.iter(|| rust_1d2fe06e13d24e59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D2FE06E13D24E59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d2fe06e13d24e59(regime);
                    bencher.iter(|| reference_1d2fe06e13d24e59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_45763A1551F99E46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_45763a1551f99e46(regime);
                    bencher.iter(|| native_45763a1551f99e46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45763A1551F99E46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45763a1551f99e46(regime);
                    bencher.iter(|| rust_45763a1551f99e46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45763A1551F99E46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45763a1551f99e46(regime);
                    bencher.iter(|| reference_45763a1551f99e46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D5D7D0973E11F97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d5d7d0973e11f97(regime);
                    bencher.iter(|| rust_5d5d7d0973e11f97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D5D7D0973E11F97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d5d7d0973e11f97(regime);
                    bencher.iter(|| reference_5d5d7d0973e11f97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D947425F6B29418A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d947425f6b29418a(regime);
                    bencher.iter(|| native_d947425f6b29418a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D947425F6B29418A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d947425f6b29418a(regime);
                    bencher.iter(|| rust_d947425f6b29418a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D947425F6B29418A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d947425f6b29418a(regime);
                    bencher.iter(|| reference_d947425f6b29418a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D63AFCF3659D745.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d63afcf3659d745(regime);
                    bencher.iter(|| native_6d63afcf3659d745(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D63AFCF3659D745.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d63afcf3659d745(regime);
                    bencher.iter(|| rust_6d63afcf3659d745(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D63AFCF3659D745.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d63afcf3659d745(regime);
                    bencher.iter(|| reference_6d63afcf3659d745(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5BBF5125F6400B2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5bbf5125f6400b2b(regime);
                    bencher.iter(|| native_5bbf5125f6400b2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BBF5125F6400B2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bbf5125f6400b2b(regime);
                    bencher.iter(|| rust_5bbf5125f6400b2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BBF5125F6400B2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bbf5125f6400b2b(regime);
                    bencher.iter(|| reference_5bbf5125f6400b2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C07C4E92371D7B96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c07c4e92371d7b96(regime);
                    bencher.iter(|| rust_c07c4e92371d7b96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C07C4E92371D7B96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c07c4e92371d7b96(regime);
                    bencher.iter(|| reference_c07c4e92371d7b96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD974685CB25DFE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd974685cb25dfe0(regime);
                    bencher.iter(|| rust_dd974685cb25dfe0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD974685CB25DFE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd974685cb25dfe0(regime);
                    bencher.iter(|| reference_dd974685cb25dfe0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67F18759F7A492AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67f18759f7a492ab(regime);
                    bencher.iter(|| native_67f18759f7a492ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67F18759F7A492AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67f18759f7a492ab(regime);
                    bencher.iter(|| rust_67f18759f7a492ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67F18759F7A492AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67f18759f7a492ab(regime);
                    bencher.iter(|| reference_67f18759f7a492ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8EEA4FCE6721D4F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8eea4fce6721d4f0(regime);
                    bencher.iter(|| native_8eea4fce6721d4f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EEA4FCE6721D4F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8eea4fce6721d4f0(regime);
                    bencher.iter(|| rust_8eea4fce6721d4f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EEA4FCE6721D4F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8eea4fce6721d4f0(regime);
                    bencher.iter(|| reference_8eea4fce6721d4f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F828BD85CC93465.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f828bd85cc93465(regime);
                    bencher.iter(|| native_7f828bd85cc93465(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F828BD85CC93465.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f828bd85cc93465(regime);
                    bencher.iter(|| rust_7f828bd85cc93465(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F828BD85CC93465.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f828bd85cc93465(regime);
                    bencher.iter(|| reference_7f828bd85cc93465(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89ABEE4E5AACCCC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89abee4e5aacccc2(regime);
                    bencher.iter(|| native_89abee4e5aacccc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89ABEE4E5AACCCC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89abee4e5aacccc2(regime);
                    bencher.iter(|| rust_89abee4e5aacccc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89ABEE4E5AACCCC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89abee4e5aacccc2(regime);
                    bencher.iter(|| reference_89abee4e5aacccc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C674AC3D8FA0D1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c674ac3d8fa0d1c(regime);
                    bencher.iter(|| rust_1c674ac3d8fa0d1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C674AC3D8FA0D1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c674ac3d8fa0d1c(regime);
                    bencher.iter(|| reference_1c674ac3d8fa0d1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BF08D4A1E768CFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bf08d4a1e768cfc(regime);
                    bencher.iter(|| rust_5bf08d4a1e768cfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BF08D4A1E768CFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bf08d4a1e768cfc(regime);
                    bencher.iter(|| reference_5bf08d4a1e768cfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5574DCD92F0AB8CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5574dcd92f0ab8cd(regime);
                    bencher.iter(|| native_5574dcd92f0ab8cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5574DCD92F0AB8CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5574dcd92f0ab8cd(regime);
                    bencher.iter(|| rust_5574dcd92f0ab8cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5574DCD92F0AB8CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5574dcd92f0ab8cd(regime);
                    bencher.iter(|| reference_5574dcd92f0ab8cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A5705C4C3FEF94B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a5705c4c3fef94b(regime);
                    bencher.iter(|| native_6a5705c4c3fef94b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A5705C4C3FEF94B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a5705c4c3fef94b(regime);
                    bencher.iter(|| rust_6a5705c4c3fef94b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A5705C4C3FEF94B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a5705c4c3fef94b(regime);
                    bencher.iter(|| reference_6a5705c4c3fef94b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A11AFBA4D6155475.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a11afba4d6155475(regime);
                    bencher.iter(|| native_a11afba4d6155475(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A11AFBA4D6155475.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a11afba4d6155475(regime);
                    bencher.iter(|| rust_a11afba4d6155475(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A11AFBA4D6155475.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a11afba4d6155475(regime);
                    bencher.iter(|| reference_a11afba4d6155475(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B5566136AF31083.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b5566136af31083(regime);
                    bencher.iter(|| native_7b5566136af31083(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B5566136AF31083.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b5566136af31083(regime);
                    bencher.iter(|| rust_7b5566136af31083(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B5566136AF31083.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b5566136af31083(regime);
                    bencher.iter(|| reference_7b5566136af31083(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94336E383ED42C51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94336e383ed42c51(regime);
                    bencher.iter(|| native_94336e383ed42c51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94336E383ED42C51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94336e383ed42c51(regime);
                    bencher.iter(|| rust_94336e383ed42c51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94336E383ED42C51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94336e383ed42c51(regime);
                    bencher.iter(|| reference_94336e383ed42c51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55F3F44400C64170.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55f3f44400c64170(regime);
                    bencher.iter(|| native_55f3f44400c64170(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55F3F44400C64170.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55f3f44400c64170(regime);
                    bencher.iter(|| rust_55f3f44400c64170(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55F3F44400C64170.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55f3f44400c64170(regime);
                    bencher.iter(|| reference_55f3f44400c64170(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2A409BE5FA4B5B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2a409be5fa4b5b0(regime);
                    bencher.iter(|| rust_e2a409be5fa4b5b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2A409BE5FA4B5B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2a409be5fa4b5b0(regime);
                    bencher.iter(|| reference_e2a409be5fa4b5b0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_79DCDC722060DCC5 , REFERENCE_79DCDC722060DCC5 , RUST_23A4A62572180B67 , REFERENCE_23A4A62572180B67 , NATIVE_1D2FE06E13D24E59 , RUST_1D2FE06E13D24E59 , REFERENCE_1D2FE06E13D24E59 , NATIVE_45763A1551F99E46 , RUST_45763A1551F99E46 , REFERENCE_45763A1551F99E46 , RUST_5D5D7D0973E11F97 , REFERENCE_5D5D7D0973E11F97 , NATIVE_D947425F6B29418A , RUST_D947425F6B29418A , REFERENCE_D947425F6B29418A , NATIVE_6D63AFCF3659D745 , RUST_6D63AFCF3659D745 , REFERENCE_6D63AFCF3659D745 , NATIVE_5BBF5125F6400B2B , RUST_5BBF5125F6400B2B , REFERENCE_5BBF5125F6400B2B , RUST_C07C4E92371D7B96 , REFERENCE_C07C4E92371D7B96 , RUST_DD974685CB25DFE0 , REFERENCE_DD974685CB25DFE0 , NATIVE_67F18759F7A492AB , RUST_67F18759F7A492AB , REFERENCE_67F18759F7A492AB , NATIVE_8EEA4FCE6721D4F0 , RUST_8EEA4FCE6721D4F0 , REFERENCE_8EEA4FCE6721D4F0 , NATIVE_7F828BD85CC93465 , RUST_7F828BD85CC93465 , REFERENCE_7F828BD85CC93465 , NATIVE_89ABEE4E5AACCCC2 , RUST_89ABEE4E5AACCCC2 , REFERENCE_89ABEE4E5AACCCC2 , RUST_1C674AC3D8FA0D1C , REFERENCE_1C674AC3D8FA0D1C , RUST_5BF08D4A1E768CFC , REFERENCE_5BF08D4A1E768CFC , NATIVE_5574DCD92F0AB8CD , RUST_5574DCD92F0AB8CD , REFERENCE_5574DCD92F0AB8CD , NATIVE_6A5705C4C3FEF94B , RUST_6A5705C4C3FEF94B , REFERENCE_6A5705C4C3FEF94B , NATIVE_A11AFBA4D6155475 , RUST_A11AFBA4D6155475 , REFERENCE_A11AFBA4D6155475 , NATIVE_7B5566136AF31083 , RUST_7B5566136AF31083 , REFERENCE_7B5566136AF31083 , NATIVE_94336E383ED42C51 , RUST_94336E383ED42C51 , REFERENCE_94336E383ED42C51 , NATIVE_55F3F44400C64170 , RUST_55F3F44400C64170 , REFERENCE_55F3F44400C64170 , RUST_E2A409BE5FA4B5B0 , REFERENCE_E2A409BE5FA4B5B0] , } , } ,);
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
