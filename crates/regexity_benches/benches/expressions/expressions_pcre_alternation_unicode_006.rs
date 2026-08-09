//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_006";
regexity::regex!(Native0, ".+\\.ph(p([3457s]|-s)?|t|tml)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, ".+\\.ph(p([3457s]|-s)?|t|tml)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\S+ \\(?(start|stop)?\\)? ?[/ ](\\w+)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\S+ \\(?(start|stop)?\\)? ?[/ ](\\w+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    ".{4,6}\\x00\\x01\\x00\\x01.{4}[^\\x00]+\\x00.{4}[^\\x00]+\\x00(?:\\x2e|\\x00\\x2e)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    ".{4,6}\\x00\\x01\\x00\\x01.{4}[^\\x00]+\\x00.{4}[^\\x00]+\\x00(?:\\x2e|\\x00\\x2e)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\s*([<\\[]/(?:audio|video)[>\\]])",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\s*([<\\[]/(?:audio|video)[>\\]])", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\s*([^,\\s]+?\\s+(?:'[^']+'|[^'\\s]+)),?",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\s*([^,\\s]+?\\s+(?:'[^']+'|[^'\\s]+)),?",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\s*(</?(?:param|embed)[^>]*>)\\s*",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\s*(</?(?:param|embed)[^>]*>)\\s*", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\s*(<(?:source|track)[^>]*>)\\s*", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\s*(<(?:source|track)[^>]*>)\\s*", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\s*(<>|\\(\\)|\\[\\])", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\s*(<>|\\(\\)|\\[\\])", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    ".*\"(\\w+)\".+GENERATED ALWAYS AS \\((.+)\\) (?:STORED|VIRTUAL)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    ".*\"(\\w+)\".+GENERATED ALWAYS AS \\((.+)\\) (?:STORED|VIRTUAL)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\s*class\\s(.*) < *(::)?LogStash::(Outputs|Filters|Inputs|Codecs)::(\\w+)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\s*class\\s(.*) < *(::)?LogStash::(Outputs|Filters|Inputs|Codecs)::(\\w+)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\s*(?:\\*\\/|\\?>).*", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\s*(?:\\*\\/|\\?>).*", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(?i:SHALLOW )?(?:=|!=|>=|<=|>|<|(?i:IS NOT)|(?i:IS)|(?i:NOT LIKE)|(?i:LIKE)|(?i:NOT STARTSWITH)|(?i:STARTSWITH)|(?i:NOT ENDSWITH)|(?i:ENDSWITH))",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(?i:SHALLOW )?(?:=|!=|>=|<=|>|<|(?i:IS NOT)|(?i:IS)|(?i:NOT LIKE)|(?i:LIKE)|(?i:NOT STARTSWITH)|(?i:STARTSWITH)|(?i:NOT ENDSWITH)|(?i:ENDSWITH))",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    " ?(TOOKY)[ _\\-]([^;/]{1,100}) ?(?:Build|;)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    " ?(TOOKY)[ _\\-]([^;/]{1,100}) ?(?:Build|;)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\r?\\n(\\s|\\t)?", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\r?\\n(\\s|\\t)?", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\s(OR|AND)\\s", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\s(OR|AND)\\s", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[\\d._-](alpha|beta|rc\\d)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[\\d._-](alpha|beta|rc\\d)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "[\\w\\.]\\\\u(FFFB|FEFF|FFF9|FFFA|200C|202E|202D)[\\w\\.]",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "[\\w\\.]\\\\u(FFFB|FEFF|FFF9|FFFA|200C|202E|202D)[\\w\\.]",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\sAND\\s|\\sOR\\s", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\sAND\\s|\\sOR\\s", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "<br />(\\s*</?(?:p|li|div|dl|dd|dt|th|pre|td|ul|ol)[^>]*>)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "<br />(\\s*</?(?:p|li|div|dl|dd|dt|th|pre|td|ul|ol)[^>]*>)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "; (ONEPLUS [a-zA-Z]\\d+)(?: Build|;? {0,2}\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "; (ONEPLUS [a-zA-Z]\\d+)(?: Build|;? {0,2}\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "; (ONE [a-zA-Z]\\d+)(?: Build|;? {0,2}\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "; (ONE [a-zA-Z]\\d+)(?: Build|;? {0,2}\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "; (RCT\\w+)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "; (RCT\\w+)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; (@TAB-[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "; (@TAB-[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "; Sony (Tablet[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "; Sony (Tablet[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    " ((?:SCH)\\-[A-Za-z0-9 ]{1,50})(/?[^ ]*|) Build",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    " ((?:SCH)\\-[A-Za-z0-9 ]{1,50})(/?[^ ]*|) Build",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    " (VT\\d{2}[A-Za-z]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    " (VT\\d{2}[A-Za-z]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; (moto[ a-zA-z0-9()]{0,50});((?: Build|.{0,50}\\) AppleWebKit))",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; (moto[ a-zA-z0-9()]{0,50});((?: Build|.{0,50}\\) AppleWebKit))",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; (OnePlus[ a-zA-z0-9]{0,50});((?: Build|.{0,50}\\) AppleWebKit))",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; (OnePlus[ a-zA-z0-9]{0,50});((?: Build|.{0,50}\\) AppleWebKit))",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, " E<( (\\d+) | ([A-Za-z]+) )> ", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, " E<( (\\d+) | ([A-Za-z]+) )> ", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "module (\\w+) module (\\w+) class\\s(.*) < *(::)?LogStash::(Outputs|Filters|Inputs|Codecs)::(\\w+)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "module (\\w+) module (\\w+) class\\s(.*) < *(::)?LogStash::(Outputs|Filters|Inputs|Codecs)::(\\w+)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "<p>([^<]+)</(div|address|form)>", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "<p>([^<]+)</(div|address|form)>", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "; RCA (\\w+)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "; RCA (\\w+)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3548usize,
        id: "55e101d597e7c1e6",
        pattern: ".+\\.ph(p([3457s]|-s)?|t|tml)",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Storefront/Framework/Media/StorefrontMediaUploader.php",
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
        index: 7296usize,
        id: "42be95c487c99221",
        pattern: "\\S+ \\(?(start|stop)?\\)? ?[/ ](\\w+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/provider/service/upstart.rb",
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
        index: 3563usize,
        id: "1de48eacb95dcf95",
        pattern: ".{4,6}\\x00\\x01\\x00\\x01.{4}[^\\x00]+\\x00.{4}[^\\x00]+\\x00(?:\\x2e|\\x00\\x2e)",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2016-9147/CVE-2016-9147.rules",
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
        index: 8201usize,
        id: "dacc8855b73013c9",
        pattern: "\\s*([<\\[]/(?:audio|video)[>\\]])",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 8204usize,
        id: "a46dc5d877f13f78",
        pattern: "\\s*([^,\\s]+?\\s+(?:'[^']+'|[^'\\s]+)),?",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/TreeIO/nexus.pm",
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
        index: 8176usize,
        id: "2203b001b9ce78f2",
        pattern: "\\s*(</?(?:param|embed)[^>]*>)\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 8175usize,
        id: "24057a01b4da2d80",
        pattern: "\\s*(<(?:source|track)[^>]*>)\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 8177usize,
        id: "a5f8638f176fbc56",
        pattern: "\\s*(<>|\\(\\)|\\[\\])",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_addressbook.php",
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
        index: 3423usize,
        id: "05f19159d0e7bd00",
        pattern: ".*\"(\\w+)\".+GENERATED ALWAYS AS \\((.+)\\) (?:STORED|VIRTUAL)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/sqlite3_adapter.rb",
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
        index: 8278usize,
        id: "2cb51a12d52384ac",
        pattern: "\\s*class\\s(.*) < *(::)?LogStash::(Outputs|Filters|Inputs|Codecs)::(\\w+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/tools/logstash-docgen/lib/logstash/docgen/static_parser.rb",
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
        index: 8185usize,
        id: "713e3897886d3118",
        pattern: "\\s*(?:\\*\\/|\\?>).*",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/functions.php",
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
        index: 1602usize,
        id: "aefdab17c2afe34a",
        pattern: "(?i:SHALLOW )?(?:=|!=|>=|<=|>|<|(?i:IS NOT)|(?i:IS)|(?i:NOT LIKE)|(?i:LIKE)|(?i:NOT STARTSWITH)|(?i:STARTSWITH)|(?i:NOT ENDSWITH)|(?i:ENDSWITH))",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/SQL.pm",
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
        index: 141usize,
        id: "4285d9f8c78295aa",
        pattern: " ?(TOOKY)[ _\\-]([^;/]{1,100}) ?(?:Build|;)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 8131usize,
        id: "6741724ecb04a64d",
        pattern: "\\r?\\n(\\s|\\t)?",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_mime.php",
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
        index: 8152usize,
        id: "bc79a7cb3703dbb6",
        pattern: "\\s(OR|AND)\\s",
        engine: "PHP PCRE2",
        url: "https://github.com/doctrine/orm/blob/d9b9ff73016bf598ae07515f97289ce8074e97a5/src/Query/Expr/Composite.php",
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
        index: 5676usize,
        id: "df78724899ea4199",
        pattern: "[\\d._-](alpha|beta|rc\\d)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formula_auditor.rb",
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
        index: 5799usize,
        id: "1b4e9e41f5d67930",
        pattern: "[\\w\\.]\\\\u(FFFB|FEFF|FFF9|FFFA|200C|202E|202D)[\\w\\.]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 8338usize,
        id: "bea919cbf65722d1",
        pattern: "\\sAND\\s|\\sOR\\s",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/DB_query_builder.php",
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
        index: 4375usize,
        id: "1dc63b35cba5df5b",
        pattern: "<br />(\\s*</?(?:p|li|div|dl|dd|dt|th|pre|td|ul|ol)[^>]*>)",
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
        index: 3744usize,
        id: "786730f6540be239",
        pattern: "; (ONEPLUS [a-zA-Z]\\d+)(?: Build|;? {0,2}\\) AppleWebKit)",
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
        index: 3743usize,
        id: "e67a71f42ecd9c9d",
        pattern: "; (ONE [a-zA-Z]\\d+)(?: Build|;? {0,2}\\) AppleWebKit)",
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
        index: 3747usize,
        id: "dd150d9327a09747",
        pattern: "; (RCT\\w+)(?: Build|\\) AppleWebKit)",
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
        index: 3740usize,
        id: "6ce6a14351886f55",
        pattern: "; (@TAB-[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3774usize,
        id: "ded5b3b1c87569c6",
        pattern: "; Sony (Tablet[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 97usize,
        id: "f2083845895881d0",
        pattern: " ((?:SCH)\\-[A-Za-z0-9 ]{1,50})(/?[^ ]*|) Build",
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
        index: 124usize,
        id: "c9f8a1e56a2d6eb1",
        pattern: " (VT\\d{2}[A-Za-z]*)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3749usize,
        id: "36d25b030c553f70",
        pattern: "; (moto[ a-zA-z0-9()]{0,50});((?: Build|.{0,50}\\) AppleWebKit))",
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
        index: 3746usize,
        id: "a5fb2acff364d03c",
        pattern: "; (OnePlus[ a-zA-z0-9]{0,50});((?: Build|.{0,50}\\) AppleWebKit))",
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
        index: 145usize,
        id: "04ee24c6ed30623b",
        pattern: " E<( (\\d+) | ([A-Za-z]+) )> ",
        engine: "Perl Regexp",
        url: "https://github.com/tokuhirom/Minilla/blob/422453438178b3cbbd5a8b9146e586ad6c2e74c5/lib/Minilla/Metadata.pm",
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
        index: 13555usize,
        id: "4697477d7ce524b5",
        pattern: "module (\\w+) module (\\w+) class\\s(.*) < *(::)?LogStash::(Outputs|Filters|Inputs|Codecs)::(\\w+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/tools/logstash-docgen/lib/logstash/docgen/static_parser.rb",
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
        index: 4434usize,
        id: "5e6c548d5eff9210",
        pattern: "<p>([^<]+)</(div|address|form)>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 3773usize,
        id: "afc2a9ff1fb0c4ce",
        pattern: "; RCA (\\w+)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
    fn setup_native_55e101d597e7c1e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55E101D597E7C1E6,
        GROUP_NAME,
        "count_pcre_ph_p_3457s_s_55e101d597e7c1e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55e101d597e7c1e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55e101d597e7c1e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55e101d597e7c1e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55e101d597e7c1e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55e101d597e7c1e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55e101d597e7c1e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55e101d597e7c1e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55e101d597e7c1e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_55e101d597e7c1e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55e101d597e7c1e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_55e101d597e7c1e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55e101d597e7c1e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55e101d597e7c1e6)]
    fn native_55e101d597e7c1e6(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55e101d597e7c1e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55e101d597e7c1e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55E101D597E7C1E6,
        GROUP_NAME,
        "count_rust_ph_p_3457s_s_55e101d597e7c1e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55e101d597e7c1e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55e101d597e7c1e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55e101d597e7c1e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55e101d597e7c1e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55e101d597e7c1e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55e101d597e7c1e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55e101d597e7c1e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55e101d597e7c1e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55e101d597e7c1e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55e101d597e7c1e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55e101d597e7c1e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55e101d597e7c1e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55e101d597e7c1e6)]
    fn rust_55e101d597e7c1e6(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55e101d597e7c1e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55e101d597e7c1e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55E101D597E7C1E6,
        GROUP_NAME,
        "count_rust_ph_p_3457s_s_55e101d597e7c1e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55e101d597e7c1e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55e101d597e7c1e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55e101d597e7c1e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55e101d597e7c1e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55e101d597e7c1e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55e101d597e7c1e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55e101d597e7c1e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55e101d597e7c1e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55e101d597e7c1e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55e101d597e7c1e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55e101d597e7c1e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55e101d597e7c1e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55e101d597e7c1e6)]
    fn reference_55e101d597e7c1e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55e101d597e7c1e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_42be95c487c99221(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_42BE95C487C99221,
        GROUP_NAME,
        "count_pcre_s_start_stop_w_42be95c487c99221"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_42be95c487c99221)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42be95c487c99221)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42be95c487c99221)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42be95c487c99221)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42be95c487c99221)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42be95c487c99221)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42be95c487c99221)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42be95c487c99221)]
    #[bench::space_run(args = (8usize), setup = setup_native_42be95c487c99221)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42be95c487c99221)]
    #[bench::alternating(args = (10usize), setup = setup_native_42be95c487c99221)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42be95c487c99221)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42be95c487c99221)]
    fn native_42be95c487c99221(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42be95c487c99221"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42be95c487c99221(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42BE95C487C99221,
        GROUP_NAME,
        "count_rust_s_start_stop_w_42be95c487c99221"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42be95c487c99221)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42be95c487c99221)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42be95c487c99221)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42be95c487c99221)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42be95c487c99221)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42be95c487c99221)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42be95c487c99221)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42be95c487c99221)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42be95c487c99221)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42be95c487c99221)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42be95c487c99221)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42be95c487c99221)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42be95c487c99221)]
    fn rust_42be95c487c99221(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42be95c487c99221"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42be95c487c99221(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42BE95C487C99221,
        GROUP_NAME,
        "count_rust_s_start_stop_w_42be95c487c99221"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42be95c487c99221)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42be95c487c99221)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42be95c487c99221)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42be95c487c99221)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42be95c487c99221)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42be95c487c99221)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42be95c487c99221)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42be95c487c99221)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42be95c487c99221)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42be95c487c99221)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42be95c487c99221)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42be95c487c99221)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42be95c487c99221)]
    fn reference_42be95c487c99221(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42be95c487c99221"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1de48eacb95dcf95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1DE48EACB95DCF95,
        GROUP_NAME,
        "count_rust_4_6_x00_x01_1de48eacb95dcf95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1de48eacb95dcf95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1de48eacb95dcf95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1de48eacb95dcf95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1de48eacb95dcf95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1de48eacb95dcf95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1de48eacb95dcf95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1de48eacb95dcf95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1de48eacb95dcf95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1de48eacb95dcf95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1de48eacb95dcf95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1de48eacb95dcf95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1de48eacb95dcf95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1de48eacb95dcf95)]
    fn rust_1de48eacb95dcf95(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1de48eacb95dcf95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1de48eacb95dcf95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DE48EACB95DCF95,
        GROUP_NAME,
        "count_rust_4_6_x00_x01_1de48eacb95dcf95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1de48eacb95dcf95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1de48eacb95dcf95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1de48eacb95dcf95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1de48eacb95dcf95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1de48eacb95dcf95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1de48eacb95dcf95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1de48eacb95dcf95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1de48eacb95dcf95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1de48eacb95dcf95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1de48eacb95dcf95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1de48eacb95dcf95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1de48eacb95dcf95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1de48eacb95dcf95)]
    fn reference_1de48eacb95dcf95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1de48eacb95dcf95"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dacc8855b73013c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DACC8855B73013C9,
        GROUP_NAME,
        "count_pcre_s_audio_video_dacc8855b73013c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dacc8855b73013c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dacc8855b73013c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dacc8855b73013c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dacc8855b73013c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dacc8855b73013c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dacc8855b73013c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dacc8855b73013c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dacc8855b73013c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_dacc8855b73013c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dacc8855b73013c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_dacc8855b73013c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dacc8855b73013c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dacc8855b73013c9)]
    fn native_dacc8855b73013c9(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dacc8855b73013c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dacc8855b73013c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DACC8855B73013C9,
        GROUP_NAME,
        "count_rust_s_audio_video_dacc8855b73013c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dacc8855b73013c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dacc8855b73013c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dacc8855b73013c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dacc8855b73013c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dacc8855b73013c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dacc8855b73013c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dacc8855b73013c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dacc8855b73013c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dacc8855b73013c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dacc8855b73013c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dacc8855b73013c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dacc8855b73013c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dacc8855b73013c9)]
    fn rust_dacc8855b73013c9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dacc8855b73013c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dacc8855b73013c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DACC8855B73013C9,
        GROUP_NAME,
        "count_rust_s_audio_video_dacc8855b73013c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dacc8855b73013c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dacc8855b73013c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dacc8855b73013c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dacc8855b73013c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dacc8855b73013c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dacc8855b73013c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dacc8855b73013c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dacc8855b73013c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dacc8855b73013c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dacc8855b73013c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dacc8855b73013c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dacc8855b73013c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dacc8855b73013c9)]
    fn reference_dacc8855b73013c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dacc8855b73013c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a46dc5d877f13f78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A46DC5D877F13F78,
        GROUP_NAME,
        "count_pcre_s_s_s_s_a46dc5d877f13f78"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a46dc5d877f13f78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a46dc5d877f13f78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a46dc5d877f13f78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a46dc5d877f13f78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a46dc5d877f13f78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a46dc5d877f13f78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a46dc5d877f13f78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a46dc5d877f13f78)]
    #[bench::space_run(args = (8usize), setup = setup_native_a46dc5d877f13f78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a46dc5d877f13f78)]
    #[bench::alternating(args = (10usize), setup = setup_native_a46dc5d877f13f78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a46dc5d877f13f78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a46dc5d877f13f78)]
    fn native_a46dc5d877f13f78(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a46dc5d877f13f78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a46dc5d877f13f78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A46DC5D877F13F78,
        GROUP_NAME,
        "count_rust_s_s_s_s_a46dc5d877f13f78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a46dc5d877f13f78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a46dc5d877f13f78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a46dc5d877f13f78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a46dc5d877f13f78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a46dc5d877f13f78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a46dc5d877f13f78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a46dc5d877f13f78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a46dc5d877f13f78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a46dc5d877f13f78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a46dc5d877f13f78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a46dc5d877f13f78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a46dc5d877f13f78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a46dc5d877f13f78)]
    fn rust_a46dc5d877f13f78(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a46dc5d877f13f78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a46dc5d877f13f78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A46DC5D877F13F78,
        GROUP_NAME,
        "count_rust_s_s_s_s_a46dc5d877f13f78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a46dc5d877f13f78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a46dc5d877f13f78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a46dc5d877f13f78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a46dc5d877f13f78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a46dc5d877f13f78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a46dc5d877f13f78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a46dc5d877f13f78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a46dc5d877f13f78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a46dc5d877f13f78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a46dc5d877f13f78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a46dc5d877f13f78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a46dc5d877f13f78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a46dc5d877f13f78)]
    fn reference_a46dc5d877f13f78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a46dc5d877f13f78"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2203b001b9ce78f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2203B001B9CE78F2,
        GROUP_NAME,
        "count_pcre_s_param_embed_s_2203b001b9ce78f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2203b001b9ce78f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2203b001b9ce78f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2203b001b9ce78f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2203b001b9ce78f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2203b001b9ce78f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2203b001b9ce78f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2203b001b9ce78f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2203b001b9ce78f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_2203b001b9ce78f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2203b001b9ce78f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_2203b001b9ce78f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2203b001b9ce78f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2203b001b9ce78f2)]
    fn native_2203b001b9ce78f2(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2203b001b9ce78f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2203b001b9ce78f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2203B001B9CE78F2,
        GROUP_NAME,
        "count_rust_s_param_embed_s_2203b001b9ce78f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2203b001b9ce78f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2203b001b9ce78f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2203b001b9ce78f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2203b001b9ce78f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2203b001b9ce78f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2203b001b9ce78f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2203b001b9ce78f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2203b001b9ce78f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2203b001b9ce78f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2203b001b9ce78f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2203b001b9ce78f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2203b001b9ce78f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2203b001b9ce78f2)]
    fn rust_2203b001b9ce78f2(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2203b001b9ce78f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2203b001b9ce78f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2203B001B9CE78F2,
        GROUP_NAME,
        "count_rust_s_param_embed_s_2203b001b9ce78f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2203b001b9ce78f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2203b001b9ce78f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2203b001b9ce78f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2203b001b9ce78f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2203b001b9ce78f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2203b001b9ce78f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2203b001b9ce78f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2203b001b9ce78f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2203b001b9ce78f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2203b001b9ce78f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2203b001b9ce78f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2203b001b9ce78f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2203b001b9ce78f2)]
    fn reference_2203b001b9ce78f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2203b001b9ce78f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_24057a01b4da2d80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_24057A01B4DA2D80,
        GROUP_NAME,
        "count_pcre_s_source_track_s_24057a01b4da2d80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_24057a01b4da2d80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_24057a01b4da2d80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_24057a01b4da2d80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_24057a01b4da2d80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_24057a01b4da2d80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_24057a01b4da2d80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_24057a01b4da2d80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_24057a01b4da2d80)]
    #[bench::space_run(args = (8usize), setup = setup_native_24057a01b4da2d80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_24057a01b4da2d80)]
    #[bench::alternating(args = (10usize), setup = setup_native_24057a01b4da2d80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_24057a01b4da2d80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_24057a01b4da2d80)]
    fn native_24057a01b4da2d80(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_24057a01b4da2d80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24057a01b4da2d80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24057A01B4DA2D80,
        GROUP_NAME,
        "count_rust_s_source_track_s_24057a01b4da2d80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24057a01b4da2d80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24057a01b4da2d80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24057a01b4da2d80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24057a01b4da2d80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24057a01b4da2d80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24057a01b4da2d80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24057a01b4da2d80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24057a01b4da2d80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24057a01b4da2d80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24057a01b4da2d80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24057a01b4da2d80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24057a01b4da2d80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24057a01b4da2d80)]
    fn rust_24057a01b4da2d80(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24057a01b4da2d80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24057a01b4da2d80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24057A01B4DA2D80,
        GROUP_NAME,
        "count_rust_s_source_track_s_24057a01b4da2d80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24057a01b4da2d80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24057a01b4da2d80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24057a01b4da2d80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24057a01b4da2d80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24057a01b4da2d80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24057a01b4da2d80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24057a01b4da2d80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24057a01b4da2d80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24057a01b4da2d80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24057a01b4da2d80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24057a01b4da2d80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24057a01b4da2d80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24057a01b4da2d80)]
    fn reference_24057a01b4da2d80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24057a01b4da2d80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5f8638f176fbc56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A5F8638F176FBC56, GROUP_NAME, "count_pcre_s_a5f8638f176fbc56")]
    #[bench::empty(args = (0usize), setup = setup_native_a5f8638f176fbc56)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5f8638f176fbc56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5f8638f176fbc56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5f8638f176fbc56)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5f8638f176fbc56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5f8638f176fbc56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5f8638f176fbc56)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5f8638f176fbc56)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5f8638f176fbc56)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5f8638f176fbc56)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5f8638f176fbc56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5f8638f176fbc56)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5f8638f176fbc56)]
    fn native_a5f8638f176fbc56(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5f8638f176fbc56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5f8638f176fbc56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A5F8638F176FBC56, GROUP_NAME, "count_rust_s_a5f8638f176fbc56")]
    #[bench::empty(args = (0usize), setup = setup_rust_a5f8638f176fbc56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5f8638f176fbc56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5f8638f176fbc56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5f8638f176fbc56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5f8638f176fbc56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5f8638f176fbc56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5f8638f176fbc56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5f8638f176fbc56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5f8638f176fbc56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5f8638f176fbc56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5f8638f176fbc56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5f8638f176fbc56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5f8638f176fbc56)]
    fn rust_a5f8638f176fbc56(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5f8638f176fbc56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5f8638f176fbc56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5F8638F176FBC56,
        GROUP_NAME,
        "count_rust_s_a5f8638f176fbc56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5f8638f176fbc56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5f8638f176fbc56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5f8638f176fbc56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5f8638f176fbc56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5f8638f176fbc56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5f8638f176fbc56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5f8638f176fbc56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5f8638f176fbc56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5f8638f176fbc56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5f8638f176fbc56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5f8638f176fbc56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5f8638f176fbc56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5f8638f176fbc56)]
    fn reference_a5f8638f176fbc56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5f8638f176fbc56"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05f19159d0e7bd00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05F19159D0E7BD00,
        GROUP_NAME,
        "count_pcre_w_generated_always_as_05f19159d0e7bd00"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05f19159d0e7bd00)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05f19159d0e7bd00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05f19159d0e7bd00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05f19159d0e7bd00)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05f19159d0e7bd00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05f19159d0e7bd00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05f19159d0e7bd00)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05f19159d0e7bd00)]
    #[bench::space_run(args = (8usize), setup = setup_native_05f19159d0e7bd00)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05f19159d0e7bd00)]
    #[bench::alternating(args = (10usize), setup = setup_native_05f19159d0e7bd00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05f19159d0e7bd00)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05f19159d0e7bd00)]
    fn native_05f19159d0e7bd00(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05f19159d0e7bd00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05f19159d0e7bd00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05F19159D0E7BD00,
        GROUP_NAME,
        "count_rust_w_generated_always_as_05f19159d0e7bd00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05f19159d0e7bd00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05f19159d0e7bd00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05f19159d0e7bd00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05f19159d0e7bd00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05f19159d0e7bd00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05f19159d0e7bd00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05f19159d0e7bd00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05f19159d0e7bd00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05f19159d0e7bd00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05f19159d0e7bd00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05f19159d0e7bd00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05f19159d0e7bd00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05f19159d0e7bd00)]
    fn rust_05f19159d0e7bd00(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05f19159d0e7bd00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05f19159d0e7bd00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05F19159D0E7BD00,
        GROUP_NAME,
        "count_rust_w_generated_always_as_05f19159d0e7bd00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05f19159d0e7bd00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05f19159d0e7bd00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05f19159d0e7bd00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05f19159d0e7bd00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05f19159d0e7bd00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05f19159d0e7bd00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05f19159d0e7bd00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05f19159d0e7bd00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05f19159d0e7bd00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05f19159d0e7bd00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05f19159d0e7bd00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05f19159d0e7bd00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05f19159d0e7bd00)]
    fn reference_05f19159d0e7bd00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05f19159d0e7bd00"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2cb51a12d52384ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2CB51A12D52384AC,
        GROUP_NAME,
        "count_pcre_s_class_s_logstash_2cb51a12d52384ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2cb51a12d52384ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2cb51a12d52384ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2cb51a12d52384ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2cb51a12d52384ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2cb51a12d52384ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2cb51a12d52384ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2cb51a12d52384ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2cb51a12d52384ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_2cb51a12d52384ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2cb51a12d52384ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_2cb51a12d52384ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2cb51a12d52384ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2cb51a12d52384ac)]
    fn native_2cb51a12d52384ac(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2cb51a12d52384ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cb51a12d52384ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CB51A12D52384AC,
        GROUP_NAME,
        "count_rust_s_class_s_logstash_2cb51a12d52384ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2cb51a12d52384ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cb51a12d52384ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cb51a12d52384ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cb51a12d52384ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cb51a12d52384ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cb51a12d52384ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cb51a12d52384ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cb51a12d52384ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cb51a12d52384ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cb51a12d52384ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cb51a12d52384ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cb51a12d52384ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cb51a12d52384ac)]
    fn rust_2cb51a12d52384ac(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cb51a12d52384ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cb51a12d52384ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CB51A12D52384AC,
        GROUP_NAME,
        "count_rust_s_class_s_logstash_2cb51a12d52384ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cb51a12d52384ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cb51a12d52384ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cb51a12d52384ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cb51a12d52384ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cb51a12d52384ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cb51a12d52384ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cb51a12d52384ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cb51a12d52384ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cb51a12d52384ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cb51a12d52384ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cb51a12d52384ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cb51a12d52384ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cb51a12d52384ac)]
    fn reference_2cb51a12d52384ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cb51a12d52384ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_713e3897886d3118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_713E3897886D3118, GROUP_NAME, "count_rust_s_713e3897886d3118")]
    #[bench::empty(args = (0usize), setup = setup_rust_713e3897886d3118)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_713e3897886d3118)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_713e3897886d3118)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_713e3897886d3118)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_713e3897886d3118)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_713e3897886d3118)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_713e3897886d3118)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_713e3897886d3118)]
    #[bench::space_run(args = (8usize), setup = setup_rust_713e3897886d3118)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_713e3897886d3118)]
    #[bench::alternating(args = (10usize), setup = setup_rust_713e3897886d3118)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_713e3897886d3118)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_713e3897886d3118)]
    fn rust_713e3897886d3118(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_713e3897886d3118"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_713e3897886d3118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_713E3897886D3118,
        GROUP_NAME,
        "count_rust_s_713e3897886d3118"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_713e3897886d3118)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_713e3897886d3118)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_713e3897886d3118)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_713e3897886d3118)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_713e3897886d3118)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_713e3897886d3118)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_713e3897886d3118)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_713e3897886d3118)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_713e3897886d3118)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_713e3897886d3118)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_713e3897886d3118)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_713e3897886d3118)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_713e3897886d3118)]
    fn reference_713e3897886d3118(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_713e3897886d3118"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aefdab17c2afe34a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AEFDAB17C2AFE34A,
        GROUP_NAME,
        "count_rust_i_shallow_i_is_aefdab17c2afe34a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aefdab17c2afe34a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aefdab17c2afe34a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aefdab17c2afe34a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aefdab17c2afe34a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aefdab17c2afe34a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aefdab17c2afe34a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aefdab17c2afe34a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aefdab17c2afe34a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aefdab17c2afe34a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aefdab17c2afe34a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aefdab17c2afe34a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aefdab17c2afe34a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aefdab17c2afe34a)]
    fn rust_aefdab17c2afe34a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aefdab17c2afe34a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aefdab17c2afe34a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEFDAB17C2AFE34A,
        GROUP_NAME,
        "count_rust_i_shallow_i_is_aefdab17c2afe34a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aefdab17c2afe34a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aefdab17c2afe34a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aefdab17c2afe34a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aefdab17c2afe34a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aefdab17c2afe34a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aefdab17c2afe34a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aefdab17c2afe34a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aefdab17c2afe34a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aefdab17c2afe34a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aefdab17c2afe34a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aefdab17c2afe34a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aefdab17c2afe34a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aefdab17c2afe34a)]
    fn reference_aefdab17c2afe34a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aefdab17c2afe34a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4285d9f8c78295aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4285D9F8C78295AA,
        GROUP_NAME,
        "count_pcre_tooky_1_100_build_4285d9f8c78295aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4285d9f8c78295aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4285d9f8c78295aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4285d9f8c78295aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4285d9f8c78295aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4285d9f8c78295aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4285d9f8c78295aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4285d9f8c78295aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4285d9f8c78295aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_4285d9f8c78295aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4285d9f8c78295aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_4285d9f8c78295aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4285d9f8c78295aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4285d9f8c78295aa)]
    fn native_4285d9f8c78295aa(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4285d9f8c78295aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4285d9f8c78295aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4285D9F8C78295AA,
        GROUP_NAME,
        "count_rust_tooky_1_100_build_4285d9f8c78295aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4285d9f8c78295aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4285d9f8c78295aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4285d9f8c78295aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4285d9f8c78295aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4285d9f8c78295aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4285d9f8c78295aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4285d9f8c78295aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4285d9f8c78295aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4285d9f8c78295aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4285d9f8c78295aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4285d9f8c78295aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4285d9f8c78295aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4285d9f8c78295aa)]
    fn rust_4285d9f8c78295aa(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4285d9f8c78295aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4285d9f8c78295aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4285D9F8C78295AA,
        GROUP_NAME,
        "count_rust_tooky_1_100_build_4285d9f8c78295aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4285d9f8c78295aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4285d9f8c78295aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4285d9f8c78295aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4285d9f8c78295aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4285d9f8c78295aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4285d9f8c78295aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4285d9f8c78295aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4285d9f8c78295aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4285d9f8c78295aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4285d9f8c78295aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4285d9f8c78295aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4285d9f8c78295aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4285d9f8c78295aa)]
    fn reference_4285d9f8c78295aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4285d9f8c78295aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6741724ecb04a64d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6741724ECB04A64D,
        GROUP_NAME,
        "count_rust_r_n_s_t_6741724ecb04a64d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6741724ecb04a64d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6741724ecb04a64d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6741724ecb04a64d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6741724ecb04a64d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6741724ecb04a64d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6741724ecb04a64d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6741724ecb04a64d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6741724ecb04a64d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6741724ecb04a64d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6741724ecb04a64d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6741724ecb04a64d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6741724ecb04a64d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6741724ecb04a64d)]
    fn rust_6741724ecb04a64d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6741724ecb04a64d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6741724ecb04a64d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6741724ECB04A64D,
        GROUP_NAME,
        "count_rust_r_n_s_t_6741724ecb04a64d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6741724ecb04a64d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6741724ecb04a64d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6741724ecb04a64d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6741724ecb04a64d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6741724ecb04a64d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6741724ecb04a64d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6741724ecb04a64d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6741724ecb04a64d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6741724ecb04a64d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6741724ecb04a64d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6741724ecb04a64d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6741724ecb04a64d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6741724ecb04a64d)]
    fn reference_6741724ecb04a64d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6741724ecb04a64d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc79a7cb3703dbb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC79A7CB3703DBB6,
        GROUP_NAME,
        "count_pcre_s_or_and_s_bc79a7cb3703dbb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc79a7cb3703dbb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc79a7cb3703dbb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc79a7cb3703dbb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc79a7cb3703dbb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc79a7cb3703dbb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc79a7cb3703dbb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc79a7cb3703dbb6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc79a7cb3703dbb6)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc79a7cb3703dbb6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc79a7cb3703dbb6)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc79a7cb3703dbb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc79a7cb3703dbb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc79a7cb3703dbb6)]
    fn native_bc79a7cb3703dbb6(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc79a7cb3703dbb6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc79a7cb3703dbb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC79A7CB3703DBB6,
        GROUP_NAME,
        "count_rust_s_or_and_s_bc79a7cb3703dbb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc79a7cb3703dbb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc79a7cb3703dbb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc79a7cb3703dbb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc79a7cb3703dbb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc79a7cb3703dbb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc79a7cb3703dbb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc79a7cb3703dbb6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc79a7cb3703dbb6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc79a7cb3703dbb6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc79a7cb3703dbb6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc79a7cb3703dbb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc79a7cb3703dbb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc79a7cb3703dbb6)]
    fn rust_bc79a7cb3703dbb6(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc79a7cb3703dbb6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc79a7cb3703dbb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC79A7CB3703DBB6,
        GROUP_NAME,
        "count_rust_s_or_and_s_bc79a7cb3703dbb6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc79a7cb3703dbb6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc79a7cb3703dbb6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc79a7cb3703dbb6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc79a7cb3703dbb6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc79a7cb3703dbb6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc79a7cb3703dbb6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc79a7cb3703dbb6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc79a7cb3703dbb6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc79a7cb3703dbb6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc79a7cb3703dbb6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc79a7cb3703dbb6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc79a7cb3703dbb6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc79a7cb3703dbb6)]
    fn reference_bc79a7cb3703dbb6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc79a7cb3703dbb6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df78724899ea4199(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF78724899EA4199,
        GROUP_NAME,
        "count_pcre_d_alpha_beta_rc_df78724899ea4199"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df78724899ea4199)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df78724899ea4199)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df78724899ea4199)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df78724899ea4199)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df78724899ea4199)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df78724899ea4199)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df78724899ea4199)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df78724899ea4199)]
    #[bench::space_run(args = (8usize), setup = setup_native_df78724899ea4199)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df78724899ea4199)]
    #[bench::alternating(args = (10usize), setup = setup_native_df78724899ea4199)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df78724899ea4199)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df78724899ea4199)]
    fn native_df78724899ea4199(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df78724899ea4199"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df78724899ea4199(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF78724899EA4199,
        GROUP_NAME,
        "count_rust_d_alpha_beta_rc_df78724899ea4199"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df78724899ea4199)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df78724899ea4199)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df78724899ea4199)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df78724899ea4199)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df78724899ea4199)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df78724899ea4199)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df78724899ea4199)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df78724899ea4199)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df78724899ea4199)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df78724899ea4199)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df78724899ea4199)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df78724899ea4199)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df78724899ea4199)]
    fn rust_df78724899ea4199(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df78724899ea4199"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df78724899ea4199(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF78724899EA4199,
        GROUP_NAME,
        "count_rust_d_alpha_beta_rc_df78724899ea4199"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df78724899ea4199)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df78724899ea4199)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df78724899ea4199)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df78724899ea4199)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df78724899ea4199)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df78724899ea4199)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df78724899ea4199)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df78724899ea4199)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df78724899ea4199)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df78724899ea4199)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df78724899ea4199)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df78724899ea4199)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df78724899ea4199)]
    fn reference_df78724899ea4199(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df78724899ea4199"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b4e9e41f5d67930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B4E9E41F5D67930,
        GROUP_NAME,
        "count_pcre_w_u_fffb_feff_1b4e9e41f5d67930"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b4e9e41f5d67930)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b4e9e41f5d67930)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b4e9e41f5d67930)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b4e9e41f5d67930)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b4e9e41f5d67930)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b4e9e41f5d67930)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b4e9e41f5d67930)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b4e9e41f5d67930)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b4e9e41f5d67930)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b4e9e41f5d67930)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b4e9e41f5d67930)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b4e9e41f5d67930)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b4e9e41f5d67930)]
    fn native_1b4e9e41f5d67930(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b4e9e41f5d67930"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b4e9e41f5d67930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B4E9E41F5D67930,
        GROUP_NAME,
        "count_rust_w_u_fffb_feff_1b4e9e41f5d67930"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b4e9e41f5d67930)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b4e9e41f5d67930)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b4e9e41f5d67930)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b4e9e41f5d67930)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b4e9e41f5d67930)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b4e9e41f5d67930)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b4e9e41f5d67930)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b4e9e41f5d67930)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b4e9e41f5d67930)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b4e9e41f5d67930)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b4e9e41f5d67930)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b4e9e41f5d67930)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b4e9e41f5d67930)]
    fn rust_1b4e9e41f5d67930(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b4e9e41f5d67930"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b4e9e41f5d67930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B4E9E41F5D67930,
        GROUP_NAME,
        "count_rust_w_u_fffb_feff_1b4e9e41f5d67930"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b4e9e41f5d67930)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b4e9e41f5d67930)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b4e9e41f5d67930)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b4e9e41f5d67930)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b4e9e41f5d67930)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b4e9e41f5d67930)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b4e9e41f5d67930)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b4e9e41f5d67930)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b4e9e41f5d67930)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b4e9e41f5d67930)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b4e9e41f5d67930)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b4e9e41f5d67930)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b4e9e41f5d67930)]
    fn reference_1b4e9e41f5d67930(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b4e9e41f5d67930"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bea919cbf65722d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEA919CBF65722D1,
        GROUP_NAME,
        "count_rust_sand_s_sor_s_bea919cbf65722d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bea919cbf65722d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bea919cbf65722d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bea919cbf65722d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bea919cbf65722d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bea919cbf65722d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bea919cbf65722d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bea919cbf65722d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bea919cbf65722d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bea919cbf65722d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bea919cbf65722d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bea919cbf65722d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bea919cbf65722d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bea919cbf65722d1)]
    fn rust_bea919cbf65722d1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bea919cbf65722d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bea919cbf65722d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEA919CBF65722D1,
        GROUP_NAME,
        "count_rust_sand_s_sor_s_bea919cbf65722d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bea919cbf65722d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bea919cbf65722d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bea919cbf65722d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bea919cbf65722d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bea919cbf65722d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bea919cbf65722d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bea919cbf65722d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bea919cbf65722d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bea919cbf65722d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bea919cbf65722d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bea919cbf65722d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bea919cbf65722d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bea919cbf65722d1)]
    fn reference_bea919cbf65722d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bea919cbf65722d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1dc63b35cba5df5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1DC63B35CBA5DF5B,
        GROUP_NAME,
        "count_rust_br_s_p_li_1dc63b35cba5df5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1dc63b35cba5df5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1dc63b35cba5df5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1dc63b35cba5df5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1dc63b35cba5df5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1dc63b35cba5df5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1dc63b35cba5df5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1dc63b35cba5df5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1dc63b35cba5df5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1dc63b35cba5df5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1dc63b35cba5df5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1dc63b35cba5df5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1dc63b35cba5df5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1dc63b35cba5df5b)]
    fn rust_1dc63b35cba5df5b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1dc63b35cba5df5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1dc63b35cba5df5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DC63B35CBA5DF5B,
        GROUP_NAME,
        "count_rust_br_s_p_li_1dc63b35cba5df5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1dc63b35cba5df5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1dc63b35cba5df5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1dc63b35cba5df5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1dc63b35cba5df5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1dc63b35cba5df5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1dc63b35cba5df5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1dc63b35cba5df5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1dc63b35cba5df5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1dc63b35cba5df5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1dc63b35cba5df5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1dc63b35cba5df5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1dc63b35cba5df5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1dc63b35cba5df5b)]
    fn reference_1dc63b35cba5df5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1dc63b35cba5df5b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_786730f6540be239(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_786730F6540BE239,
        GROUP_NAME,
        "count_pcre_oneplus_a_za_z_786730f6540be239"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_786730f6540be239)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_786730f6540be239)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_786730f6540be239)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_786730f6540be239)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_786730f6540be239)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_786730f6540be239)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_786730f6540be239)]
    #[bench::zero_run(args = (7usize), setup = setup_native_786730f6540be239)]
    #[bench::space_run(args = (8usize), setup = setup_native_786730f6540be239)]
    #[bench::newline_run(args = (9usize), setup = setup_native_786730f6540be239)]
    #[bench::alternating(args = (10usize), setup = setup_native_786730f6540be239)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_786730f6540be239)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_786730f6540be239)]
    fn native_786730f6540be239(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_786730f6540be239"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_786730f6540be239(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_786730F6540BE239,
        GROUP_NAME,
        "count_rust_oneplus_a_za_z_786730f6540be239"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_786730f6540be239)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_786730f6540be239)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_786730f6540be239)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_786730f6540be239)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_786730f6540be239)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_786730f6540be239)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_786730f6540be239)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_786730f6540be239)]
    #[bench::space_run(args = (8usize), setup = setup_rust_786730f6540be239)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_786730f6540be239)]
    #[bench::alternating(args = (10usize), setup = setup_rust_786730f6540be239)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_786730f6540be239)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_786730f6540be239)]
    fn rust_786730f6540be239(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_786730f6540be239"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_786730f6540be239(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_786730F6540BE239,
        GROUP_NAME,
        "count_rust_oneplus_a_za_z_786730f6540be239"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_786730f6540be239)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_786730f6540be239)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_786730f6540be239)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_786730f6540be239)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_786730f6540be239)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_786730f6540be239)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_786730f6540be239)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_786730f6540be239)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_786730f6540be239)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_786730f6540be239)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_786730f6540be239)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_786730f6540be239)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_786730f6540be239)]
    fn reference_786730f6540be239(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_786730f6540be239"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e67a71f42ecd9c9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E67A71F42ECD9C9D,
        GROUP_NAME,
        "count_pcre_one_a_za_z_e67a71f42ecd9c9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e67a71f42ecd9c9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e67a71f42ecd9c9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e67a71f42ecd9c9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e67a71f42ecd9c9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e67a71f42ecd9c9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e67a71f42ecd9c9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e67a71f42ecd9c9d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e67a71f42ecd9c9d)]
    #[bench::space_run(args = (8usize), setup = setup_native_e67a71f42ecd9c9d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e67a71f42ecd9c9d)]
    #[bench::alternating(args = (10usize), setup = setup_native_e67a71f42ecd9c9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e67a71f42ecd9c9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e67a71f42ecd9c9d)]
    fn native_e67a71f42ecd9c9d(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e67a71f42ecd9c9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e67a71f42ecd9c9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E67A71F42ECD9C9D,
        GROUP_NAME,
        "count_rust_one_a_za_z_e67a71f42ecd9c9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e67a71f42ecd9c9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e67a71f42ecd9c9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e67a71f42ecd9c9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e67a71f42ecd9c9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e67a71f42ecd9c9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e67a71f42ecd9c9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e67a71f42ecd9c9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e67a71f42ecd9c9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e67a71f42ecd9c9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e67a71f42ecd9c9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e67a71f42ecd9c9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e67a71f42ecd9c9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e67a71f42ecd9c9d)]
    fn rust_e67a71f42ecd9c9d(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e67a71f42ecd9c9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e67a71f42ecd9c9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E67A71F42ECD9C9D,
        GROUP_NAME,
        "count_rust_one_a_za_z_e67a71f42ecd9c9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e67a71f42ecd9c9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e67a71f42ecd9c9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e67a71f42ecd9c9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e67a71f42ecd9c9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e67a71f42ecd9c9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e67a71f42ecd9c9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e67a71f42ecd9c9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e67a71f42ecd9c9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e67a71f42ecd9c9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e67a71f42ecd9c9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e67a71f42ecd9c9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e67a71f42ecd9c9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e67a71f42ecd9c9d)]
    fn reference_e67a71f42ecd9c9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e67a71f42ecd9c9d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd150d9327a09747(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD150D9327A09747,
        GROUP_NAME,
        "count_pcre_rct_w_build_applewebkit_dd150d9327a09747"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd150d9327a09747)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd150d9327a09747)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd150d9327a09747)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd150d9327a09747)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd150d9327a09747)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd150d9327a09747)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd150d9327a09747)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd150d9327a09747)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd150d9327a09747)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd150d9327a09747)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd150d9327a09747)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd150d9327a09747)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd150d9327a09747)]
    fn native_dd150d9327a09747(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd150d9327a09747"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd150d9327a09747(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD150D9327A09747,
        GROUP_NAME,
        "count_rust_rct_w_build_applewebkit_dd150d9327a09747"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd150d9327a09747)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd150d9327a09747)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd150d9327a09747)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd150d9327a09747)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd150d9327a09747)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd150d9327a09747)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd150d9327a09747)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd150d9327a09747)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd150d9327a09747)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd150d9327a09747)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd150d9327a09747)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd150d9327a09747)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd150d9327a09747)]
    fn rust_dd150d9327a09747(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd150d9327a09747"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd150d9327a09747(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD150D9327A09747,
        GROUP_NAME,
        "count_rust_rct_w_build_applewebkit_dd150d9327a09747"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd150d9327a09747)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd150d9327a09747)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd150d9327a09747)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd150d9327a09747)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd150d9327a09747)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd150d9327a09747)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd150d9327a09747)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd150d9327a09747)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd150d9327a09747)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd150d9327a09747)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd150d9327a09747)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd150d9327a09747)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd150d9327a09747)]
    fn reference_dd150d9327a09747(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd150d9327a09747"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ce6a14351886f55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6CE6A14351886F55,
        GROUP_NAME,
        "count_pcre_tab_1_100_build_6ce6a14351886f55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ce6a14351886f55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ce6a14351886f55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ce6a14351886f55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ce6a14351886f55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ce6a14351886f55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ce6a14351886f55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ce6a14351886f55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ce6a14351886f55)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ce6a14351886f55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ce6a14351886f55)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ce6a14351886f55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ce6a14351886f55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ce6a14351886f55)]
    fn native_6ce6a14351886f55(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ce6a14351886f55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ce6a14351886f55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6CE6A14351886F55,
        GROUP_NAME,
        "count_rust_tab_1_100_build_6ce6a14351886f55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ce6a14351886f55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ce6a14351886f55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ce6a14351886f55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ce6a14351886f55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ce6a14351886f55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ce6a14351886f55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ce6a14351886f55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ce6a14351886f55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ce6a14351886f55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ce6a14351886f55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ce6a14351886f55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ce6a14351886f55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ce6a14351886f55)]
    fn rust_6ce6a14351886f55(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ce6a14351886f55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ce6a14351886f55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CE6A14351886F55,
        GROUP_NAME,
        "count_rust_tab_1_100_build_6ce6a14351886f55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ce6a14351886f55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ce6a14351886f55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ce6a14351886f55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ce6a14351886f55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ce6a14351886f55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ce6a14351886f55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ce6a14351886f55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ce6a14351886f55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ce6a14351886f55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ce6a14351886f55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ce6a14351886f55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ce6a14351886f55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ce6a14351886f55)]
    fn reference_6ce6a14351886f55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ce6a14351886f55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ded5b3b1c87569c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DED5B3B1C87569C6,
        GROUP_NAME,
        "count_pcre_sony_tablet_1_100_ded5b3b1c87569c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ded5b3b1c87569c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ded5b3b1c87569c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ded5b3b1c87569c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ded5b3b1c87569c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ded5b3b1c87569c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ded5b3b1c87569c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ded5b3b1c87569c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ded5b3b1c87569c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_ded5b3b1c87569c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ded5b3b1c87569c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_ded5b3b1c87569c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ded5b3b1c87569c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ded5b3b1c87569c6)]
    fn native_ded5b3b1c87569c6(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ded5b3b1c87569c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ded5b3b1c87569c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DED5B3B1C87569C6,
        GROUP_NAME,
        "count_rust_sony_tablet_1_100_ded5b3b1c87569c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ded5b3b1c87569c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ded5b3b1c87569c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ded5b3b1c87569c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ded5b3b1c87569c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ded5b3b1c87569c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ded5b3b1c87569c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ded5b3b1c87569c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ded5b3b1c87569c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ded5b3b1c87569c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ded5b3b1c87569c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ded5b3b1c87569c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ded5b3b1c87569c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ded5b3b1c87569c6)]
    fn rust_ded5b3b1c87569c6(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ded5b3b1c87569c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ded5b3b1c87569c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DED5B3B1C87569C6,
        GROUP_NAME,
        "count_rust_sony_tablet_1_100_ded5b3b1c87569c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ded5b3b1c87569c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ded5b3b1c87569c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ded5b3b1c87569c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ded5b3b1c87569c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ded5b3b1c87569c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ded5b3b1c87569c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ded5b3b1c87569c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ded5b3b1c87569c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ded5b3b1c87569c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ded5b3b1c87569c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ded5b3b1c87569c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ded5b3b1c87569c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ded5b3b1c87569c6)]
    fn reference_ded5b3b1c87569c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ded5b3b1c87569c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f2083845895881d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F2083845895881D0,
        GROUP_NAME,
        "count_pcre_sch_a_za_z0_f2083845895881d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f2083845895881d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f2083845895881d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f2083845895881d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f2083845895881d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f2083845895881d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f2083845895881d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f2083845895881d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f2083845895881d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_f2083845895881d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f2083845895881d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_f2083845895881d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f2083845895881d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f2083845895881d0)]
    fn native_f2083845895881d0(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f2083845895881d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2083845895881d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2083845895881D0,
        GROUP_NAME,
        "count_rust_sch_a_za_z0_f2083845895881d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2083845895881d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2083845895881d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2083845895881d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2083845895881d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2083845895881d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2083845895881d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2083845895881d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2083845895881d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2083845895881d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2083845895881d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2083845895881d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2083845895881d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2083845895881d0)]
    fn rust_f2083845895881d0(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2083845895881d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2083845895881d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2083845895881D0,
        GROUP_NAME,
        "count_rust_sch_a_za_z0_f2083845895881d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2083845895881d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2083845895881d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2083845895881d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2083845895881d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2083845895881d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2083845895881d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2083845895881d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2083845895881d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2083845895881d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2083845895881d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2083845895881d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2083845895881d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2083845895881d0)]
    fn reference_f2083845895881d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2083845895881d0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c9f8a1e56a2d6eb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C9F8A1E56A2D6EB1,
        GROUP_NAME,
        "count_pcre_vt_d_2_a_c9f8a1e56a2d6eb1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c9f8a1e56a2d6eb1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c9f8a1e56a2d6eb1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c9f8a1e56a2d6eb1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c9f8a1e56a2d6eb1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c9f8a1e56a2d6eb1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c9f8a1e56a2d6eb1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c9f8a1e56a2d6eb1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c9f8a1e56a2d6eb1)]
    #[bench::space_run(args = (8usize), setup = setup_native_c9f8a1e56a2d6eb1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c9f8a1e56a2d6eb1)]
    #[bench::alternating(args = (10usize), setup = setup_native_c9f8a1e56a2d6eb1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c9f8a1e56a2d6eb1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c9f8a1e56a2d6eb1)]
    fn native_c9f8a1e56a2d6eb1(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c9f8a1e56a2d6eb1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9f8a1e56a2d6eb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9F8A1E56A2D6EB1,
        GROUP_NAME,
        "count_rust_vt_d_2_a_c9f8a1e56a2d6eb1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9f8a1e56a2d6eb1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9f8a1e56a2d6eb1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9f8a1e56a2d6eb1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9f8a1e56a2d6eb1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9f8a1e56a2d6eb1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9f8a1e56a2d6eb1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9f8a1e56a2d6eb1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9f8a1e56a2d6eb1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9f8a1e56a2d6eb1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9f8a1e56a2d6eb1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9f8a1e56a2d6eb1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9f8a1e56a2d6eb1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9f8a1e56a2d6eb1)]
    fn rust_c9f8a1e56a2d6eb1(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9f8a1e56a2d6eb1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9f8a1e56a2d6eb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9F8A1E56A2D6EB1,
        GROUP_NAME,
        "count_rust_vt_d_2_a_c9f8a1e56a2d6eb1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9f8a1e56a2d6eb1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9f8a1e56a2d6eb1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9f8a1e56a2d6eb1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9f8a1e56a2d6eb1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9f8a1e56a2d6eb1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9f8a1e56a2d6eb1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9f8a1e56a2d6eb1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9f8a1e56a2d6eb1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9f8a1e56a2d6eb1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9f8a1e56a2d6eb1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9f8a1e56a2d6eb1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9f8a1e56a2d6eb1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9f8a1e56a2d6eb1)]
    fn reference_c9f8a1e56a2d6eb1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9f8a1e56a2d6eb1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36d25b030c553f70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36D25B030C553F70,
        GROUP_NAME,
        "count_pcre_moto_a_za_z0_36d25b030c553f70"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36d25b030c553f70)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36d25b030c553f70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36d25b030c553f70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36d25b030c553f70)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36d25b030c553f70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36d25b030c553f70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36d25b030c553f70)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36d25b030c553f70)]
    #[bench::space_run(args = (8usize), setup = setup_native_36d25b030c553f70)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36d25b030c553f70)]
    #[bench::alternating(args = (10usize), setup = setup_native_36d25b030c553f70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36d25b030c553f70)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36d25b030c553f70)]
    fn native_36d25b030c553f70(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36d25b030c553f70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36d25b030c553f70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36D25B030C553F70,
        GROUP_NAME,
        "count_rust_moto_a_za_z0_36d25b030c553f70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36d25b030c553f70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36d25b030c553f70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36d25b030c553f70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36d25b030c553f70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36d25b030c553f70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36d25b030c553f70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36d25b030c553f70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36d25b030c553f70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36d25b030c553f70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36d25b030c553f70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36d25b030c553f70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36d25b030c553f70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36d25b030c553f70)]
    fn rust_36d25b030c553f70(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36d25b030c553f70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36d25b030c553f70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36D25B030C553F70,
        GROUP_NAME,
        "count_rust_moto_a_za_z0_36d25b030c553f70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36d25b030c553f70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36d25b030c553f70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36d25b030c553f70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36d25b030c553f70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36d25b030c553f70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36d25b030c553f70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36d25b030c553f70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36d25b030c553f70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36d25b030c553f70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36d25b030c553f70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36d25b030c553f70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36d25b030c553f70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36d25b030c553f70)]
    fn reference_36d25b030c553f70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36d25b030c553f70"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5fb2acff364d03c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5FB2ACFF364D03C,
        GROUP_NAME,
        "count_pcre_oneplus_a_za_z0_a5fb2acff364d03c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5fb2acff364d03c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5fb2acff364d03c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5fb2acff364d03c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5fb2acff364d03c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5fb2acff364d03c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5fb2acff364d03c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5fb2acff364d03c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5fb2acff364d03c)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5fb2acff364d03c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5fb2acff364d03c)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5fb2acff364d03c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5fb2acff364d03c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5fb2acff364d03c)]
    fn native_a5fb2acff364d03c(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5fb2acff364d03c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5fb2acff364d03c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5FB2ACFF364D03C,
        GROUP_NAME,
        "count_rust_oneplus_a_za_z0_a5fb2acff364d03c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5fb2acff364d03c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5fb2acff364d03c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5fb2acff364d03c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5fb2acff364d03c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5fb2acff364d03c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5fb2acff364d03c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5fb2acff364d03c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5fb2acff364d03c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5fb2acff364d03c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5fb2acff364d03c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5fb2acff364d03c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5fb2acff364d03c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5fb2acff364d03c)]
    fn rust_a5fb2acff364d03c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5fb2acff364d03c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5fb2acff364d03c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5FB2ACFF364D03C,
        GROUP_NAME,
        "count_rust_oneplus_a_za_z0_a5fb2acff364d03c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5fb2acff364d03c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5fb2acff364d03c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5fb2acff364d03c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5fb2acff364d03c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5fb2acff364d03c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5fb2acff364d03c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5fb2acff364d03c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5fb2acff364d03c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5fb2acff364d03c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5fb2acff364d03c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5fb2acff364d03c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5fb2acff364d03c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5fb2acff364d03c)]
    fn reference_a5fb2acff364d03c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5fb2acff364d03c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_04ee24c6ed30623b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_04EE24C6ED30623B,
        GROUP_NAME,
        "count_pcre_e_d_a_za_04ee24c6ed30623b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_04ee24c6ed30623b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_04ee24c6ed30623b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_04ee24c6ed30623b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_04ee24c6ed30623b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_04ee24c6ed30623b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_04ee24c6ed30623b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_04ee24c6ed30623b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_04ee24c6ed30623b)]
    #[bench::space_run(args = (8usize), setup = setup_native_04ee24c6ed30623b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_04ee24c6ed30623b)]
    #[bench::alternating(args = (10usize), setup = setup_native_04ee24c6ed30623b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_04ee24c6ed30623b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_04ee24c6ed30623b)]
    fn native_04ee24c6ed30623b(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_04ee24c6ed30623b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04ee24c6ed30623b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04EE24C6ED30623B,
        GROUP_NAME,
        "count_rust_e_d_a_za_04ee24c6ed30623b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04ee24c6ed30623b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04ee24c6ed30623b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04ee24c6ed30623b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04ee24c6ed30623b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04ee24c6ed30623b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04ee24c6ed30623b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04ee24c6ed30623b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04ee24c6ed30623b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04ee24c6ed30623b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04ee24c6ed30623b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04ee24c6ed30623b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04ee24c6ed30623b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04ee24c6ed30623b)]
    fn rust_04ee24c6ed30623b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04ee24c6ed30623b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04ee24c6ed30623b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04EE24C6ED30623B,
        GROUP_NAME,
        "count_rust_e_d_a_za_04ee24c6ed30623b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04ee24c6ed30623b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04ee24c6ed30623b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04ee24c6ed30623b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04ee24c6ed30623b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04ee24c6ed30623b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04ee24c6ed30623b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04ee24c6ed30623b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04ee24c6ed30623b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04ee24c6ed30623b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04ee24c6ed30623b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04ee24c6ed30623b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04ee24c6ed30623b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04ee24c6ed30623b)]
    fn reference_04ee24c6ed30623b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04ee24c6ed30623b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4697477d7ce524b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4697477D7CE524B5,
        GROUP_NAME,
        "count_pcre_module_w_module_w_4697477d7ce524b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4697477d7ce524b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4697477d7ce524b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4697477d7ce524b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4697477d7ce524b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4697477d7ce524b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4697477d7ce524b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4697477d7ce524b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4697477d7ce524b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_4697477d7ce524b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4697477d7ce524b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_4697477d7ce524b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4697477d7ce524b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4697477d7ce524b5)]
    fn native_4697477d7ce524b5(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4697477d7ce524b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4697477d7ce524b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4697477D7CE524B5,
        GROUP_NAME,
        "count_rust_module_w_module_w_4697477d7ce524b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4697477d7ce524b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4697477d7ce524b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4697477d7ce524b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4697477d7ce524b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4697477d7ce524b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4697477d7ce524b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4697477d7ce524b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4697477d7ce524b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4697477d7ce524b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4697477d7ce524b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4697477d7ce524b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4697477d7ce524b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4697477d7ce524b5)]
    fn rust_4697477d7ce524b5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4697477d7ce524b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4697477d7ce524b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4697477D7CE524B5,
        GROUP_NAME,
        "count_rust_module_w_module_w_4697477d7ce524b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4697477d7ce524b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4697477d7ce524b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4697477d7ce524b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4697477d7ce524b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4697477d7ce524b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4697477d7ce524b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4697477d7ce524b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4697477d7ce524b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4697477d7ce524b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4697477d7ce524b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4697477d7ce524b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4697477d7ce524b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4697477d7ce524b5)]
    fn reference_4697477d7ce524b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4697477d7ce524b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e6c548d5eff9210(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E6C548D5EFF9210,
        GROUP_NAME,
        "count_rust_p_div_address_form_5e6c548d5eff9210"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e6c548d5eff9210)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e6c548d5eff9210)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e6c548d5eff9210)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e6c548d5eff9210)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e6c548d5eff9210)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e6c548d5eff9210)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e6c548d5eff9210)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e6c548d5eff9210)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e6c548d5eff9210)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e6c548d5eff9210)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e6c548d5eff9210)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e6c548d5eff9210)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e6c548d5eff9210)]
    fn rust_5e6c548d5eff9210(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e6c548d5eff9210"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e6c548d5eff9210(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E6C548D5EFF9210,
        GROUP_NAME,
        "count_rust_p_div_address_form_5e6c548d5eff9210"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e6c548d5eff9210)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e6c548d5eff9210)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e6c548d5eff9210)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e6c548d5eff9210)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e6c548d5eff9210)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e6c548d5eff9210)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e6c548d5eff9210)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e6c548d5eff9210)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e6c548d5eff9210)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e6c548d5eff9210)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e6c548d5eff9210)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e6c548d5eff9210)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e6c548d5eff9210)]
    fn reference_5e6c548d5eff9210(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e6c548d5eff9210"
        );
        std::hint::black_box(result)
    }
    fn setup_native_afc2a9ff1fb0c4ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFC2A9FF1FB0C4CE,
        GROUP_NAME,
        "count_pcre_rca_w_build_applewebkit_afc2a9ff1fb0c4ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_afc2a9ff1fb0c4ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_afc2a9ff1fb0c4ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_afc2a9ff1fb0c4ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_afc2a9ff1fb0c4ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_afc2a9ff1fb0c4ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_afc2a9ff1fb0c4ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_afc2a9ff1fb0c4ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_afc2a9ff1fb0c4ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_afc2a9ff1fb0c4ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_afc2a9ff1fb0c4ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_afc2a9ff1fb0c4ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_afc2a9ff1fb0c4ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_afc2a9ff1fb0c4ce)]
    fn native_afc2a9ff1fb0c4ce(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_afc2a9ff1fb0c4ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afc2a9ff1fb0c4ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFC2A9FF1FB0C4CE,
        GROUP_NAME,
        "count_rust_rca_w_build_applewebkit_afc2a9ff1fb0c4ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afc2a9ff1fb0c4ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afc2a9ff1fb0c4ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afc2a9ff1fb0c4ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afc2a9ff1fb0c4ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afc2a9ff1fb0c4ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afc2a9ff1fb0c4ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afc2a9ff1fb0c4ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afc2a9ff1fb0c4ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afc2a9ff1fb0c4ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afc2a9ff1fb0c4ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afc2a9ff1fb0c4ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afc2a9ff1fb0c4ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afc2a9ff1fb0c4ce)]
    fn rust_afc2a9ff1fb0c4ce(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afc2a9ff1fb0c4ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afc2a9ff1fb0c4ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFC2A9FF1FB0C4CE,
        GROUP_NAME,
        "count_rust_rca_w_build_applewebkit_afc2a9ff1fb0c4ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afc2a9ff1fb0c4ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afc2a9ff1fb0c4ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afc2a9ff1fb0c4ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afc2a9ff1fb0c4ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afc2a9ff1fb0c4ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afc2a9ff1fb0c4ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afc2a9ff1fb0c4ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afc2a9ff1fb0c4ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afc2a9ff1fb0c4ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afc2a9ff1fb0c4ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afc2a9ff1fb0c4ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afc2a9ff1fb0c4ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afc2a9ff1fb0c4ce)]
    fn reference_afc2a9ff1fb0c4ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afc2a9ff1fb0c4ce"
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
                criterion::BenchmarkId::new(NATIVE_55E101D597E7C1E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55e101d597e7c1e6(regime);
                    bencher.iter(|| native_55e101d597e7c1e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55E101D597E7C1E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55e101d597e7c1e6(regime);
                    bencher.iter(|| rust_55e101d597e7c1e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55E101D597E7C1E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55e101d597e7c1e6(regime);
                    bencher.iter(|| reference_55e101d597e7c1e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_42BE95C487C99221.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42be95c487c99221(regime);
                    bencher.iter(|| native_42be95c487c99221(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42BE95C487C99221.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42be95c487c99221(regime);
                    bencher.iter(|| rust_42be95c487c99221(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42BE95C487C99221.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42be95c487c99221(regime);
                    bencher.iter(|| reference_42be95c487c99221(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DE48EACB95DCF95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1de48eacb95dcf95(regime);
                    bencher.iter(|| rust_1de48eacb95dcf95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DE48EACB95DCF95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1de48eacb95dcf95(regime);
                    bencher.iter(|| reference_1de48eacb95dcf95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DACC8855B73013C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dacc8855b73013c9(regime);
                    bencher.iter(|| native_dacc8855b73013c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DACC8855B73013C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dacc8855b73013c9(regime);
                    bencher.iter(|| rust_dacc8855b73013c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DACC8855B73013C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dacc8855b73013c9(regime);
                    bencher.iter(|| reference_dacc8855b73013c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A46DC5D877F13F78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a46dc5d877f13f78(regime);
                    bencher.iter(|| native_a46dc5d877f13f78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A46DC5D877F13F78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a46dc5d877f13f78(regime);
                    bencher.iter(|| rust_a46dc5d877f13f78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A46DC5D877F13F78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a46dc5d877f13f78(regime);
                    bencher.iter(|| reference_a46dc5d877f13f78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2203B001B9CE78F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2203b001b9ce78f2(regime);
                    bencher.iter(|| native_2203b001b9ce78f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2203B001B9CE78F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2203b001b9ce78f2(regime);
                    bencher.iter(|| rust_2203b001b9ce78f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2203B001B9CE78F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2203b001b9ce78f2(regime);
                    bencher.iter(|| reference_2203b001b9ce78f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_24057A01B4DA2D80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_24057a01b4da2d80(regime);
                    bencher.iter(|| native_24057a01b4da2d80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24057A01B4DA2D80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24057a01b4da2d80(regime);
                    bencher.iter(|| rust_24057a01b4da2d80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24057A01B4DA2D80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24057a01b4da2d80(regime);
                    bencher.iter(|| reference_24057a01b4da2d80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5F8638F176FBC56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5f8638f176fbc56(regime);
                    bencher.iter(|| native_a5f8638f176fbc56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5F8638F176FBC56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5f8638f176fbc56(regime);
                    bencher.iter(|| rust_a5f8638f176fbc56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5F8638F176FBC56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5f8638f176fbc56(regime);
                    bencher.iter(|| reference_a5f8638f176fbc56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05F19159D0E7BD00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05f19159d0e7bd00(regime);
                    bencher.iter(|| native_05f19159d0e7bd00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05F19159D0E7BD00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05f19159d0e7bd00(regime);
                    bencher.iter(|| rust_05f19159d0e7bd00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05F19159D0E7BD00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05f19159d0e7bd00(regime);
                    bencher.iter(|| reference_05f19159d0e7bd00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CB51A12D52384AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2cb51a12d52384ac(regime);
                    bencher.iter(|| native_2cb51a12d52384ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CB51A12D52384AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cb51a12d52384ac(regime);
                    bencher.iter(|| rust_2cb51a12d52384ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CB51A12D52384AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cb51a12d52384ac(regime);
                    bencher.iter(|| reference_2cb51a12d52384ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_713E3897886D3118.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_713e3897886d3118(regime);
                    bencher.iter(|| rust_713e3897886d3118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_713E3897886D3118.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_713e3897886d3118(regime);
                    bencher.iter(|| reference_713e3897886d3118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEFDAB17C2AFE34A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aefdab17c2afe34a(regime);
                    bencher.iter(|| rust_aefdab17c2afe34a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEFDAB17C2AFE34A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aefdab17c2afe34a(regime);
                    bencher.iter(|| reference_aefdab17c2afe34a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4285D9F8C78295AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4285d9f8c78295aa(regime);
                    bencher.iter(|| native_4285d9f8c78295aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4285D9F8C78295AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4285d9f8c78295aa(regime);
                    bencher.iter(|| rust_4285d9f8c78295aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4285D9F8C78295AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4285d9f8c78295aa(regime);
                    bencher.iter(|| reference_4285d9f8c78295aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6741724ECB04A64D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6741724ecb04a64d(regime);
                    bencher.iter(|| rust_6741724ecb04a64d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6741724ECB04A64D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6741724ecb04a64d(regime);
                    bencher.iter(|| reference_6741724ecb04a64d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC79A7CB3703DBB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc79a7cb3703dbb6(regime);
                    bencher.iter(|| native_bc79a7cb3703dbb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC79A7CB3703DBB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc79a7cb3703dbb6(regime);
                    bencher.iter(|| rust_bc79a7cb3703dbb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC79A7CB3703DBB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc79a7cb3703dbb6(regime);
                    bencher.iter(|| reference_bc79a7cb3703dbb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF78724899EA4199.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df78724899ea4199(regime);
                    bencher.iter(|| native_df78724899ea4199(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF78724899EA4199.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df78724899ea4199(regime);
                    bencher.iter(|| rust_df78724899ea4199(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF78724899EA4199.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df78724899ea4199(regime);
                    bencher.iter(|| reference_df78724899ea4199(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B4E9E41F5D67930.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b4e9e41f5d67930(regime);
                    bencher.iter(|| native_1b4e9e41f5d67930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B4E9E41F5D67930.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b4e9e41f5d67930(regime);
                    bencher.iter(|| rust_1b4e9e41f5d67930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B4E9E41F5D67930.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b4e9e41f5d67930(regime);
                    bencher.iter(|| reference_1b4e9e41f5d67930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEA919CBF65722D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bea919cbf65722d1(regime);
                    bencher.iter(|| rust_bea919cbf65722d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEA919CBF65722D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bea919cbf65722d1(regime);
                    bencher.iter(|| reference_bea919cbf65722d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DC63B35CBA5DF5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1dc63b35cba5df5b(regime);
                    bencher.iter(|| rust_1dc63b35cba5df5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DC63B35CBA5DF5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1dc63b35cba5df5b(regime);
                    bencher.iter(|| reference_1dc63b35cba5df5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_786730F6540BE239.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_786730f6540be239(regime);
                    bencher.iter(|| native_786730f6540be239(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_786730F6540BE239.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_786730f6540be239(regime);
                    bencher.iter(|| rust_786730f6540be239(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_786730F6540BE239.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_786730f6540be239(regime);
                    bencher.iter(|| reference_786730f6540be239(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E67A71F42ECD9C9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e67a71f42ecd9c9d(regime);
                    bencher.iter(|| native_e67a71f42ecd9c9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E67A71F42ECD9C9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e67a71f42ecd9c9d(regime);
                    bencher.iter(|| rust_e67a71f42ecd9c9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E67A71F42ECD9C9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e67a71f42ecd9c9d(regime);
                    bencher.iter(|| reference_e67a71f42ecd9c9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD150D9327A09747.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd150d9327a09747(regime);
                    bencher.iter(|| native_dd150d9327a09747(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD150D9327A09747.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd150d9327a09747(regime);
                    bencher.iter(|| rust_dd150d9327a09747(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD150D9327A09747.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd150d9327a09747(regime);
                    bencher.iter(|| reference_dd150d9327a09747(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6CE6A14351886F55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ce6a14351886f55(regime);
                    bencher.iter(|| native_6ce6a14351886f55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CE6A14351886F55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ce6a14351886f55(regime);
                    bencher.iter(|| rust_6ce6a14351886f55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CE6A14351886F55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ce6a14351886f55(regime);
                    bencher.iter(|| reference_6ce6a14351886f55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DED5B3B1C87569C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ded5b3b1c87569c6(regime);
                    bencher.iter(|| native_ded5b3b1c87569c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DED5B3B1C87569C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ded5b3b1c87569c6(regime);
                    bencher.iter(|| rust_ded5b3b1c87569c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DED5B3B1C87569C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ded5b3b1c87569c6(regime);
                    bencher.iter(|| reference_ded5b3b1c87569c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F2083845895881D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f2083845895881d0(regime);
                    bencher.iter(|| native_f2083845895881d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2083845895881D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2083845895881d0(regime);
                    bencher.iter(|| rust_f2083845895881d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2083845895881D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2083845895881d0(regime);
                    bencher.iter(|| reference_f2083845895881d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C9F8A1E56A2D6EB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c9f8a1e56a2d6eb1(regime);
                    bencher.iter(|| native_c9f8a1e56a2d6eb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9F8A1E56A2D6EB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9f8a1e56a2d6eb1(regime);
                    bencher.iter(|| rust_c9f8a1e56a2d6eb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9F8A1E56A2D6EB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9f8a1e56a2d6eb1(regime);
                    bencher.iter(|| reference_c9f8a1e56a2d6eb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36D25B030C553F70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36d25b030c553f70(regime);
                    bencher.iter(|| native_36d25b030c553f70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36D25B030C553F70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36d25b030c553f70(regime);
                    bencher.iter(|| rust_36d25b030c553f70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36D25B030C553F70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36d25b030c553f70(regime);
                    bencher.iter(|| reference_36d25b030c553f70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5FB2ACFF364D03C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5fb2acff364d03c(regime);
                    bencher.iter(|| native_a5fb2acff364d03c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5FB2ACFF364D03C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5fb2acff364d03c(regime);
                    bencher.iter(|| rust_a5fb2acff364d03c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5FB2ACFF364D03C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5fb2acff364d03c(regime);
                    bencher.iter(|| reference_a5fb2acff364d03c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_04EE24C6ED30623B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_04ee24c6ed30623b(regime);
                    bencher.iter(|| native_04ee24c6ed30623b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04EE24C6ED30623B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04ee24c6ed30623b(regime);
                    bencher.iter(|| rust_04ee24c6ed30623b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04EE24C6ED30623B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04ee24c6ed30623b(regime);
                    bencher.iter(|| reference_04ee24c6ed30623b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4697477D7CE524B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4697477d7ce524b5(regime);
                    bencher.iter(|| native_4697477d7ce524b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4697477D7CE524B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4697477d7ce524b5(regime);
                    bencher.iter(|| rust_4697477d7ce524b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4697477D7CE524B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4697477d7ce524b5(regime);
                    bencher.iter(|| reference_4697477d7ce524b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E6C548D5EFF9210.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e6c548d5eff9210(regime);
                    bencher.iter(|| rust_5e6c548d5eff9210(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E6C548D5EFF9210.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e6c548d5eff9210(regime);
                    bencher.iter(|| reference_5e6c548d5eff9210(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFC2A9FF1FB0C4CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_afc2a9ff1fb0c4ce(regime);
                    bencher.iter(|| native_afc2a9ff1fb0c4ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFC2A9FF1FB0C4CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afc2a9ff1fb0c4ce(regime);
                    bencher.iter(|| rust_afc2a9ff1fb0c4ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFC2A9FF1FB0C4CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afc2a9ff1fb0c4ce(regime);
                    bencher.iter(|| reference_afc2a9ff1fb0c4ce(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_55E101D597E7C1E6 , RUST_55E101D597E7C1E6 , REFERENCE_55E101D597E7C1E6 , NATIVE_42BE95C487C99221 , RUST_42BE95C487C99221 , REFERENCE_42BE95C487C99221 , RUST_1DE48EACB95DCF95 , REFERENCE_1DE48EACB95DCF95 , NATIVE_DACC8855B73013C9 , RUST_DACC8855B73013C9 , REFERENCE_DACC8855B73013C9 , NATIVE_A46DC5D877F13F78 , RUST_A46DC5D877F13F78 , REFERENCE_A46DC5D877F13F78 , NATIVE_2203B001B9CE78F2 , RUST_2203B001B9CE78F2 , REFERENCE_2203B001B9CE78F2 , NATIVE_24057A01B4DA2D80 , RUST_24057A01B4DA2D80 , REFERENCE_24057A01B4DA2D80 , NATIVE_A5F8638F176FBC56 , RUST_A5F8638F176FBC56 , REFERENCE_A5F8638F176FBC56 , NATIVE_05F19159D0E7BD00 , RUST_05F19159D0E7BD00 , REFERENCE_05F19159D0E7BD00 , NATIVE_2CB51A12D52384AC , RUST_2CB51A12D52384AC , REFERENCE_2CB51A12D52384AC , RUST_713E3897886D3118 , REFERENCE_713E3897886D3118 , RUST_AEFDAB17C2AFE34A , REFERENCE_AEFDAB17C2AFE34A , NATIVE_4285D9F8C78295AA , RUST_4285D9F8C78295AA , REFERENCE_4285D9F8C78295AA , RUST_6741724ECB04A64D , REFERENCE_6741724ECB04A64D , NATIVE_BC79A7CB3703DBB6 , RUST_BC79A7CB3703DBB6 , REFERENCE_BC79A7CB3703DBB6 , NATIVE_DF78724899EA4199 , RUST_DF78724899EA4199 , REFERENCE_DF78724899EA4199 , NATIVE_1B4E9E41F5D67930 , RUST_1B4E9E41F5D67930 , REFERENCE_1B4E9E41F5D67930 , RUST_BEA919CBF65722D1 , REFERENCE_BEA919CBF65722D1 , RUST_1DC63B35CBA5DF5B , REFERENCE_1DC63B35CBA5DF5B , NATIVE_786730F6540BE239 , RUST_786730F6540BE239 , REFERENCE_786730F6540BE239 , NATIVE_E67A71F42ECD9C9D , RUST_E67A71F42ECD9C9D , REFERENCE_E67A71F42ECD9C9D , NATIVE_DD150D9327A09747 , RUST_DD150D9327A09747 , REFERENCE_DD150D9327A09747 , NATIVE_6CE6A14351886F55 , RUST_6CE6A14351886F55 , REFERENCE_6CE6A14351886F55 , NATIVE_DED5B3B1C87569C6 , RUST_DED5B3B1C87569C6 , REFERENCE_DED5B3B1C87569C6 , NATIVE_F2083845895881D0 , RUST_F2083845895881D0 , REFERENCE_F2083845895881D0 , NATIVE_C9F8A1E56A2D6EB1 , RUST_C9F8A1E56A2D6EB1 , REFERENCE_C9F8A1E56A2D6EB1 , NATIVE_36D25B030C553F70 , RUST_36D25B030C553F70 , REFERENCE_36D25B030C553F70 , NATIVE_A5FB2ACFF364D03C , RUST_A5FB2ACFF364D03C , REFERENCE_A5FB2ACFF364D03C , NATIVE_04EE24C6ED30623B , RUST_04EE24C6ED30623B , REFERENCE_04EE24C6ED30623B , NATIVE_4697477D7CE524B5 , RUST_4697477D7CE524B5 , REFERENCE_4697477D7CE524B5 , RUST_5E6C548D5EFF9210 , REFERENCE_5E6C548D5EFF9210 , NATIVE_AFC2A9FF1FB0C4CE , RUST_AFC2A9FF1FB0C4CE , REFERENCE_AFC2A9FF1FB0C4CE] , } , } ,);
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
