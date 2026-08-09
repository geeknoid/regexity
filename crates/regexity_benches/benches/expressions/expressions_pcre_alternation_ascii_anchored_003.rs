//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_anchored_003";
regexity::regex!(
    Native0,
    "^(left|right|top|bottom|width|height)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^(left|right|top|bottom|width|height)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(ping-service|sap xsuaa|Node-oauth|Site24x7|SAP CPI|JAEGER_SECURITY)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(ping-service|sap xsuaa|Node-oauth|Site24x7|SAP CPI|JAEGER_SECURITY)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(<>|>=|>|<=|<|=)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(<>|>=|>|<=|<|=)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(img|image|source|input|video|audio)$",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(img|image|source|input|video|audio)$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(TIP|IMPORTANT|CAUTION|WARNING|NOTE|INFO|TODO)[.:]",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(TIP|IMPORTANT|CAUTION|WARNING|NOTE|INFO|TODO)[.:]",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(ftp|gopher|news|wais|http|https|mailto):",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(ftp|gopher|news|wais|http|https|mailto):",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(bin|include|libexec|lib|sbin|share|Frameworks)(?:/| |$)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^(bin|include|libexec|lib|sbin|share|Frameworks)(?:/| |$)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(char|varchar|text|tinytext|mediumtext|longtext|set|enum)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^(char|varchar|text|tinytext|mediumtext|longtext|set|enum)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(TINYTEXT|TEXT|MEDIUMTEXT|LONGTEXT|VARCHAR|CHAR|ENUM|SET)$",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^(TINYTEXT|TEXT|MEDIUMTEXT|LONGTEXT|VARCHAR|CHAR|ENUM|SET)$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(DATE|TINYBLOB|TINYTEXT|BLOB|TEXT|MEDIUMBLOB|MEDIUMTEXT|LONGBLOB|LONGTEXT|SERIAL|BOOLEAN)$",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(DATE|TINYBLOB|TINYTEXT|BLOB|TEXT|MEDIUMBLOB|MEDIUMTEXT|LONGBLOB|LONGTEXT|SERIAL|BOOLEAN)$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(OPTIONS|GET|HEAD|POST|PUT|DELETE|TRACE|CONNECT|PROPFIND|PROPPATCH|MKCOL|COPY|MOVE|LOCK|UNLOCK|VERSION-CONTROL|REPORT|CHECKOUT|CHECKIN|UNCHECKOUT|MKWORKSPACE|UPDATE|LABEL|MERGE|BASELINE-CONTROL|MKACTIVITY|ORDERPATCH|ACL|PATCH|SEARCH)$",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(OPTIONS|GET|HEAD|POST|PUT|DELETE|TRACE|CONNECT|PROPFIND|PROPPATCH|MKCOL|COPY|MOVE|LOCK|UNLOCK|VERSION-CONTROL|REPORT|CHECKOUT|CHECKIN|UNCHECKOUT|MKWORKSPACE|UPDATE|LABEL|MERGE|BASELINE-CONTROL|MKACTIVITY|ORDERPATCH|ACL|PATCH|SEARCH)$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(htcp|htcs|htct|htc_|haie|hita|huaw|hutc|i\\-20|i\\-go|i\\-ma|i\\-mobile|i230|iac|iac\\-|iac/|ig01|im1k|inno|iris|jata|kddi|kgt|kgt/|kpt |kwc\\-|klon|lexi|lg g|lg\\-a|lg\\-b|lg\\-c|lg\\-d|lg\\-f|lg\\-g|lg\\-k|lg\\-l|lg\\-m|lg\\-o|lg\\-p|lg\\-s|lg\\-t|lg\\-u|lg\\-w|lg/k|lg/l|lg/u|lg50|lg54|lge\\-|lge/|leno|m1\\-w|m3ga|m50/|maui|mc01|mc21|mcca|medi|meri|mio8|mioa|mo01|mo02|mode|modo|mot |mot\\-|mt50|mtp1|mtv |mate|maxo|merc|mits|mobi|motv|mozz|n100|n101|n102|n202|n203|n300|n302|n500|n502|n505|n700|n701|n710|nec\\-|nem\\-|newg|neon)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(htcp|htcs|htct|htc_|haie|hita|huaw|hutc|i\\-20|i\\-go|i\\-ma|i\\-mobile|i230|iac|iac\\-|iac/|ig01|im1k|inno|iris|jata|kddi|kgt|kgt/|kpt |kwc\\-|klon|lexi|lg g|lg\\-a|lg\\-b|lg\\-c|lg\\-d|lg\\-f|lg\\-g|lg\\-k|lg\\-l|lg\\-m|lg\\-o|lg\\-p|lg\\-s|lg\\-t|lg\\-u|lg\\-w|lg/k|lg/l|lg/u|lg50|lg54|lge\\-|lge/|leno|m1\\-w|m3ga|m50/|maui|mc01|mc21|mcca|medi|meri|mio8|mioa|mo01|mo02|mode|modo|mot |mot\\-|mt50|mtp1|mtv |mate|maxo|merc|mits|mobi|motv|mozz|n100|n101|n102|n202|n203|n300|n302|n500|n502|n505|n700|n701|n710|nec\\-|nem\\-|newg|neon)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(netf|noki|nzph|o2 x|o2\\-x|opwv|owg1|opti|oran|ot\\-s|p800|pand|pg\\-1|pg\\-2|pg\\-3|pg\\-6|pg\\-8|pg\\-c|pg13|phil|pn\\-2|pt\\-g|palm|pana|pire|pock|pose|psio|qa\\-a|qc\\-2|qc\\-3|qc\\-5|qc\\-7|qc07|qc12|qc21|qc32|qc60|qci\\-|qwap|qtek|r380|r600|raks|rim9|rove|s55/|sage|sams|sc01|sch\\-|scp\\-|sdk/|se47|sec\\-|sec0|sec1|semc|sgh\\-|shar|sie\\-|sk\\-0|sl45|slid|smb3|smt5|sp01|sph\\-|spv |spv\\-|sy01|samm|sany|sava|scoo|send|siem|smar|smit|soft|sony|t\\-mo|t218|t250|t600|t610|t618|tcl\\-|tdg\\-|telm|tim\\-|ts70|tsm\\-|tsm3|tsm5|tx\\-9|tagt)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(netf|noki|nzph|o2 x|o2\\-x|opwv|owg1|opti|oran|ot\\-s|p800|pand|pg\\-1|pg\\-2|pg\\-3|pg\\-6|pg\\-8|pg\\-c|pg13|phil|pn\\-2|pt\\-g|palm|pana|pire|pock|pose|psio|qa\\-a|qc\\-2|qc\\-3|qc\\-5|qc\\-7|qc07|qc12|qc21|qc32|qc60|qci\\-|qwap|qtek|r380|r600|raks|rim9|rove|s55/|sage|sams|sc01|sch\\-|scp\\-|sdk/|se47|sec\\-|sec0|sec1|semc|sgh\\-|shar|sie\\-|sk\\-0|sl45|slid|smb3|smt5|sp01|sph\\-|spv |spv\\-|sy01|samm|sany|sava|scoo|send|siem|smar|smit|soft|sony|t\\-mo|t218|t250|t600|t610|t618|tcl\\-|tdg\\-|telm|tim\\-|ts70|tsm\\-|tsm3|tsm5|tx\\-9|tagt)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^[\\x20-\\x7E]+(sh|nc|wget|curl|echo|cat|id|uname)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^[\\x20-\\x7E]+(sh|nc|wget|curl|echo|cat|id|uname)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^[a-zA-Z]{2,3}\\.(?:gzip|tar\\.gz)$",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^[a-zA-Z]{2,3}\\.(?:gzip|tar\\.gz)$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\A(js|html|css|result|,)*\\z", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\A(js|html|css|result|,)*\\z", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[0-9]*(|_thumb)\\.jpg$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[0-9]*(|_thumb)\\.jpg$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(?:(?:http|https)://)?nt\\.dev/s/[a-z0-9]{12}/{0,1}$",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^(?:(?:http|https)://)?nt\\.dev/s/[a-z0-9]{12}/{0,1}$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\A[+-]?(?:0|[1-9][0-9]*)\\z", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\A[+-]?(?:0|[1-9][0-9]*)\\z", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^#?([0-9a-f]{3}|[0-9a-f]{6})$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^#?([0-9a-f]{3}|[0-9a-f]{6})$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^\\-?(0|[1-9][0-9]*)(\\.[0-9]{1,})$",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^\\-?(0|[1-9][0-9]*)(\\.[0-9]{1,})$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\A(?:tiny|medium|long)?(?:text|blob)\\b",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\A(?:tiny|medium|long)?(?:text|blob)\\b",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^\\* ([0-9]+) (EXISTS|RECENT|FETCH)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^\\* ([0-9]+) (EXISTS|RECENT|FETCH)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^\\[((IPv6:[0-9a-f:.]+)|([0-9.]+))\\]$",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^\\[((IPv6:[0-9a-f:.]+)|([0-9.]+))\\]$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\A#([A-Fa-f0-9]{6}|[A-Fa-f0-9]{3})\\z",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\A#([A-Fa-f0-9]{6}|[A-Fa-f0-9]{3})\\z",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^\\[#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})]$",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^\\[#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})]$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\?Iterator(|Aggregate)$", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\?Iterator(|Aggregate)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\$this(\\||$)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\$this(\\||$)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^level_(10|[0-9])$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^level_(10|[0-9])$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^-I\\/mingw(32|64)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^-I\\/mingw(32|64)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^\\* (OK|PREAUTH)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^\\* (OK|PREAUTH)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^text/(css|plain)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^text/(css|plain)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10220usize,
        id: "03dcddfd0afe8448",
        pattern: "^(left|right|top|bottom|width|height)",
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
        index: 10243usize,
        id: "0bd25add48e70625",
        pattern: "^(ping-service|sap xsuaa|Node-oauth|Site24x7|SAP CPI|JAEGER_SECURITY)",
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
        index: 8981usize,
        id: "6fb3b435996af6d3",
        pattern: "^(<>|>=|>|<=|<|=)",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/Query.php",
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
        index: 10203usize,
        id: "6c2e29df21f12e94",
        pattern: "^(img|image|source|input|video|audio)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 9602usize,
        id: "5eb37f7d34a84310",
        pattern: "^(TIP|IMPORTANT|CAUTION|WARNING|NOTE|INFO|TODO)[.:]",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/guides/rails_guides/markdown/renderer.rb",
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
        index: 10146usize,
        id: "194dc594a648f44b",
        pattern: "^(ftp|gopher|news|wais|http|https|mailto):",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI/Heuristic.pm",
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
        index: 10119usize,
        id: "04d6be2ebca4679f",
        pattern: "^(bin|include|libexec|lib|sbin|share|Frameworks)(?:/| |$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/text.rb",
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
        index: 10121usize,
        id: "d8f50135989131f3",
        pattern: "^(char|varchar|text|tinytext|mediumtext|longtext|set|enum)",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Util.php",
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
        index: 9601usize,
        id: "b246f83db26058c5",
        pattern: "^(TINYTEXT|TEXT|MEDIUMTEXT|LONGTEXT|VARCHAR|CHAR|ENUM|SET)$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Table/Table.php",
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
        index: 9541usize,
        id: "2d43cc7df5fd9fce",
        pattern: "^(DATE|TINYBLOB|TINYTEXT|BLOB|TEXT|MEDIUMBLOB|MEDIUMTEXT|LONGBLOB|LONGTEXT|SERIAL|BOOLEAN)$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Database/Routines.php",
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
        index: 9580usize,
        id: "fda6117a215134b5",
        pattern: "^(OPTIONS|GET|HEAD|POST|PUT|DELETE|TRACE|CONNECT|PROPFIND|PROPPATCH|MKCOL|COPY|MOVE|LOCK|UNLOCK|VERSION-CONTROL|REPORT|CHECKOUT|CHECKIN|UNCHECKOUT|MKWORKSPACE|UPDATE|LABEL|MERGE|BASELINE-CONTROL|MKACTIVITY|ORDERPATCH|ACL|PATCH|SEARCH)$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/AttributeValidationTool.php",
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
        index: 10156usize,
        id: "c7664be9eeb71a29",
        pattern: "^(htcp|htcs|htct|htc_|haie|hita|huaw|hutc|i\\-20|i\\-go|i\\-ma|i\\-mobile|i230|iac|iac\\-|iac/|ig01|im1k|inno|iris|jata|kddi|kgt|kgt/|kpt |kwc\\-|klon|lexi|lg g|lg\\-a|lg\\-b|lg\\-c|lg\\-d|lg\\-f|lg\\-g|lg\\-k|lg\\-l|lg\\-m|lg\\-o|lg\\-p|lg\\-s|lg\\-t|lg\\-u|lg\\-w|lg/k|lg/l|lg/u|lg50|lg54|lge\\-|lge/|leno|m1\\-w|m3ga|m50/|maui|mc01|mc21|mcca|medi|meri|mio8|mioa|mo01|mo02|mode|modo|mot |mot\\-|mt50|mtp1|mtv |mate|maxo|merc|mits|mobi|motv|mozz|n100|n101|n102|n202|n203|n300|n302|n500|n502|n505|n700|n701|n710|nec\\-|nem\\-|newg|neon)",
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
        index: 10230usize,
        id: "d77722782dc34af6",
        pattern: "^(netf|noki|nzph|o2 x|o2\\-x|opwv|owg1|opti|oran|ot\\-s|p800|pand|pg\\-1|pg\\-2|pg\\-3|pg\\-6|pg\\-8|pg\\-c|pg13|phil|pn\\-2|pt\\-g|palm|pana|pire|pock|pose|psio|qa\\-a|qc\\-2|qc\\-3|qc\\-5|qc\\-7|qc07|qc12|qc21|qc32|qc60|qci\\-|qwap|qtek|r380|r600|raks|rim9|rove|s55/|sage|sams|sc01|sch\\-|scp\\-|sdk/|se47|sec\\-|sec0|sec1|semc|sgh\\-|shar|sie\\-|sk\\-0|sl45|slid|smb3|smt5|sp01|sph\\-|spv |spv\\-|sy01|samm|sany|sava|scoo|send|siem|smar|smit|soft|sony|t\\-mo|t218|t250|t600|t610|t618|tcl\\-|tdg\\-|telm|tim\\-|ts70|tsm\\-|tsm3|tsm5|tx\\-9|tagt)",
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
        index: 11311usize,
        id: "ca3080d337305723",
        pattern: "^[\\x20-\\x7E]+(sh|nc|wget|curl|echo|cat|id|uname)",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2018-1111/cve-2018-1111.rules",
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
        index: 11585usize,
        id: "5ac246fc48f76752",
        pattern: "^[a-zA-Z]{2,3}\\.(?:gzip|tar\\.gz)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 7053usize,
        id: "547d712425839023",
        pattern: "\\A(js|html|css|result|,)*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/js_fiddle_tag.rb",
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
        index: 11040usize,
        id: "601113889f09f310",
        pattern: "^[0-9]*(|_thumb)\\.jpg$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Adapter/ImageThumbnailsRegenerator.php",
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
        index: 9025usize,
        id: "00eecebbfa97fc0e",
        pattern: "^(?:(?:http|https)://)?nt\\.dev/s/[a-z0-9]{12}/{0,1}$",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/next_tech_tag.rb",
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
        index: 7096usize,
        id: "3a94de0243b977f0",
        pattern: "\\A[+-]?(?:0|[1-9][0-9]*)\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/src/Type/Php/FilterFunctionReturnTypeHelper.php",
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
        index: 8685usize,
        id: "a7fa78d5e3e2c3b7",
        pattern: "^#?([0-9a-f]{3}|[0-9a-f]{6})$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Image_lib.php",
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
        index: 11773usize,
        id: "9ad1610c36775dab",
        pattern: "^\\-?(0|[1-9][0-9]*)(\\.[0-9]{1,})$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/Type/TypeParser.php",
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
        index: 7007usize,
        id: "c8fbe3cdbe840ab4",
        pattern: "\\A(?:tiny|medium|long)?(?:text|blob)\\b",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/mysql/schema_dumper.rb",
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
        index: 11745usize,
        id: "98d9973b3b0e1aa7",
        pattern: "^\\* ([0-9]+) (EXISTS|RECENT|FETCH)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 11875usize,
        id: "d2193a95b4ecd153",
        pattern: "^\\[((IPv6:[0-9a-f:.]+)|([0-9.]+))\\]$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 6966usize,
        id: "44fc35df28952f33",
        pattern: "\\A#([A-Fa-f0-9]{6}|[A-Fa-f0-9]{3})\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/models/organization.rb",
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
        index: 11874usize,
        id: "c65ea170c2d29b70",
        pattern: "^\\[#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})]$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Tui/Style/TailwindStylesheet.php",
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
        index: 11864usize,
        id: "9dac0e28510b8238",
        pattern: "^\\?Iterator(|Aggregate)$",
        engine: "PHP PCRE2",
        url: "https://github.com/mockery/mockery/blob/c6401d35bcd28bd997382f2dae3545355ee77865/library/Mockery/Generator/MockConfiguration.php",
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
        index: 11720usize,
        id: "1afa83866745348a",
        pattern: "^\\$this(\\||$)",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/Analyzer/CommentAnalyzer.php",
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
        index: 12695usize,
        id: "7818c28dfbb5dd26",
        pattern: "^level_(10|[0-9])$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-user.php",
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
        index: 10352usize,
        id: "824625d2384ea9a0",
        pattern: "^-I\\/mingw(32|64)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/compat/vcbuild/scripts/clink.pl",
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
        index: 11744usize,
        id: "b49411c9227cd76d",
        pattern: "^\\* (OK|PREAUTH)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 12874usize,
        id: "fc3ba6ee98580b93",
        pattern: "^text/(css|plain)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/utils/modcss.php",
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
    fn setup_rust_03dcddfd0afe8448(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03DCDDFD0AFE8448,
        GROUP_NAME,
        "count_rust_left_right_top_bottom_03dcddfd0afe8448"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03dcddfd0afe8448)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03dcddfd0afe8448)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03dcddfd0afe8448)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03dcddfd0afe8448)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03dcddfd0afe8448)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03dcddfd0afe8448)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03dcddfd0afe8448)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03dcddfd0afe8448)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03dcddfd0afe8448)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03dcddfd0afe8448)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03dcddfd0afe8448)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03dcddfd0afe8448)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03dcddfd0afe8448)]
    fn rust_03dcddfd0afe8448(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03dcddfd0afe8448"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03dcddfd0afe8448(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03DCDDFD0AFE8448,
        GROUP_NAME,
        "count_rust_left_right_top_bottom_03dcddfd0afe8448"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03dcddfd0afe8448)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03dcddfd0afe8448)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03dcddfd0afe8448)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03dcddfd0afe8448)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03dcddfd0afe8448)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03dcddfd0afe8448)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03dcddfd0afe8448)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03dcddfd0afe8448)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03dcddfd0afe8448)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03dcddfd0afe8448)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03dcddfd0afe8448)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03dcddfd0afe8448)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03dcddfd0afe8448)]
    fn reference_03dcddfd0afe8448(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03dcddfd0afe8448"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0bd25add48e70625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0BD25ADD48E70625,
        GROUP_NAME,
        "count_pcre_ping_service_sap_xsuaa_0bd25add48e70625"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0bd25add48e70625)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0bd25add48e70625)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0bd25add48e70625)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0bd25add48e70625)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0bd25add48e70625)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0bd25add48e70625)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0bd25add48e70625)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0bd25add48e70625)]
    #[bench::space_run(args = (8usize), setup = setup_native_0bd25add48e70625)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0bd25add48e70625)]
    #[bench::alternating(args = (10usize), setup = setup_native_0bd25add48e70625)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0bd25add48e70625)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0bd25add48e70625)]
    fn native_0bd25add48e70625(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0bd25add48e70625"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bd25add48e70625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BD25ADD48E70625,
        GROUP_NAME,
        "count_rust_ping_service_sap_xsuaa_0bd25add48e70625"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0bd25add48e70625)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bd25add48e70625)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bd25add48e70625)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bd25add48e70625)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bd25add48e70625)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bd25add48e70625)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bd25add48e70625)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bd25add48e70625)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bd25add48e70625)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bd25add48e70625)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bd25add48e70625)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bd25add48e70625)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bd25add48e70625)]
    fn rust_0bd25add48e70625(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bd25add48e70625"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bd25add48e70625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BD25ADD48E70625,
        GROUP_NAME,
        "count_rust_ping_service_sap_xsuaa_0bd25add48e70625"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bd25add48e70625)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bd25add48e70625)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bd25add48e70625)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bd25add48e70625)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bd25add48e70625)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bd25add48e70625)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bd25add48e70625)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bd25add48e70625)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bd25add48e70625)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bd25add48e70625)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bd25add48e70625)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bd25add48e70625)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bd25add48e70625)]
    fn reference_0bd25add48e70625(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bd25add48e70625"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6fb3b435996af6d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6FB3B435996AF6D3,
        GROUP_NAME,
        "count_pcre_pattern_6fb3b435996af6d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6fb3b435996af6d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6fb3b435996af6d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6fb3b435996af6d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6fb3b435996af6d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6fb3b435996af6d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6fb3b435996af6d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6fb3b435996af6d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6fb3b435996af6d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_6fb3b435996af6d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6fb3b435996af6d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_6fb3b435996af6d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6fb3b435996af6d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6fb3b435996af6d3)]
    fn native_6fb3b435996af6d3(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6fb3b435996af6d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6fb3b435996af6d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6FB3B435996AF6D3,
        GROUP_NAME,
        "count_rust_pattern_6fb3b435996af6d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6fb3b435996af6d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6fb3b435996af6d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6fb3b435996af6d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6fb3b435996af6d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6fb3b435996af6d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6fb3b435996af6d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6fb3b435996af6d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6fb3b435996af6d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6fb3b435996af6d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6fb3b435996af6d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6fb3b435996af6d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6fb3b435996af6d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6fb3b435996af6d3)]
    fn rust_6fb3b435996af6d3(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6fb3b435996af6d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6fb3b435996af6d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FB3B435996AF6D3,
        GROUP_NAME,
        "count_rust_pattern_6fb3b435996af6d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6fb3b435996af6d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6fb3b435996af6d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6fb3b435996af6d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6fb3b435996af6d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6fb3b435996af6d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6fb3b435996af6d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6fb3b435996af6d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6fb3b435996af6d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6fb3b435996af6d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6fb3b435996af6d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6fb3b435996af6d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6fb3b435996af6d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6fb3b435996af6d3)]
    fn reference_6fb3b435996af6d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6fb3b435996af6d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c2e29df21f12e94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C2E29DF21F12E94,
        GROUP_NAME,
        "count_pcre_img_image_source_input_6c2e29df21f12e94"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c2e29df21f12e94)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c2e29df21f12e94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c2e29df21f12e94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c2e29df21f12e94)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c2e29df21f12e94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c2e29df21f12e94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c2e29df21f12e94)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c2e29df21f12e94)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c2e29df21f12e94)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c2e29df21f12e94)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c2e29df21f12e94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c2e29df21f12e94)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c2e29df21f12e94)]
    fn native_6c2e29df21f12e94(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c2e29df21f12e94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c2e29df21f12e94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C2E29DF21F12E94,
        GROUP_NAME,
        "count_rust_img_image_source_input_6c2e29df21f12e94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c2e29df21f12e94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c2e29df21f12e94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c2e29df21f12e94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c2e29df21f12e94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c2e29df21f12e94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c2e29df21f12e94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c2e29df21f12e94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c2e29df21f12e94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c2e29df21f12e94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c2e29df21f12e94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c2e29df21f12e94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c2e29df21f12e94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c2e29df21f12e94)]
    fn rust_6c2e29df21f12e94(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c2e29df21f12e94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c2e29df21f12e94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C2E29DF21F12E94,
        GROUP_NAME,
        "count_rust_img_image_source_input_6c2e29df21f12e94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c2e29df21f12e94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c2e29df21f12e94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c2e29df21f12e94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c2e29df21f12e94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c2e29df21f12e94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c2e29df21f12e94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c2e29df21f12e94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c2e29df21f12e94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c2e29df21f12e94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c2e29df21f12e94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c2e29df21f12e94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c2e29df21f12e94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c2e29df21f12e94)]
    fn reference_6c2e29df21f12e94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c2e29df21f12e94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5eb37f7d34a84310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5EB37F7D34A84310,
        GROUP_NAME,
        "count_pcre_tip_important_caution_warnin_5eb37f7d34a84310"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5eb37f7d34a84310)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5eb37f7d34a84310)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5eb37f7d34a84310)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5eb37f7d34a84310)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5eb37f7d34a84310)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5eb37f7d34a84310)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5eb37f7d34a84310)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5eb37f7d34a84310)]
    #[bench::space_run(args = (8usize), setup = setup_native_5eb37f7d34a84310)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5eb37f7d34a84310)]
    #[bench::alternating(args = (10usize), setup = setup_native_5eb37f7d34a84310)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5eb37f7d34a84310)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5eb37f7d34a84310)]
    fn native_5eb37f7d34a84310(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5eb37f7d34a84310"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5eb37f7d34a84310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EB37F7D34A84310,
        GROUP_NAME,
        "count_rust_tip_important_caution_warnin_5eb37f7d34a84310"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5eb37f7d34a84310)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5eb37f7d34a84310)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5eb37f7d34a84310)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5eb37f7d34a84310)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5eb37f7d34a84310)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5eb37f7d34a84310)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5eb37f7d34a84310)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5eb37f7d34a84310)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5eb37f7d34a84310)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5eb37f7d34a84310)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5eb37f7d34a84310)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5eb37f7d34a84310)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5eb37f7d34a84310)]
    fn rust_5eb37f7d34a84310(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5eb37f7d34a84310"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5eb37f7d34a84310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EB37F7D34A84310,
        GROUP_NAME,
        "count_rust_tip_important_caution_warnin_5eb37f7d34a84310"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5eb37f7d34a84310)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5eb37f7d34a84310)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5eb37f7d34a84310)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5eb37f7d34a84310)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5eb37f7d34a84310)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5eb37f7d34a84310)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5eb37f7d34a84310)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5eb37f7d34a84310)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5eb37f7d34a84310)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5eb37f7d34a84310)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5eb37f7d34a84310)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5eb37f7d34a84310)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5eb37f7d34a84310)]
    fn reference_5eb37f7d34a84310(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5eb37f7d34a84310"
        );
        std::hint::black_box(result)
    }
    fn setup_native_194dc594a648f44b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_194DC594A648F44B,
        GROUP_NAME,
        "count_pcre_ftp_gopher_news_wais_194dc594a648f44b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_194dc594a648f44b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_194dc594a648f44b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_194dc594a648f44b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_194dc594a648f44b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_194dc594a648f44b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_194dc594a648f44b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_194dc594a648f44b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_194dc594a648f44b)]
    #[bench::space_run(args = (8usize), setup = setup_native_194dc594a648f44b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_194dc594a648f44b)]
    #[bench::alternating(args = (10usize), setup = setup_native_194dc594a648f44b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_194dc594a648f44b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_194dc594a648f44b)]
    fn native_194dc594a648f44b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_194dc594a648f44b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_194dc594a648f44b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_194DC594A648F44B,
        GROUP_NAME,
        "count_rust_ftp_gopher_news_wais_194dc594a648f44b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_194dc594a648f44b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_194dc594a648f44b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_194dc594a648f44b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_194dc594a648f44b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_194dc594a648f44b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_194dc594a648f44b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_194dc594a648f44b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_194dc594a648f44b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_194dc594a648f44b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_194dc594a648f44b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_194dc594a648f44b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_194dc594a648f44b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_194dc594a648f44b)]
    fn rust_194dc594a648f44b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_194dc594a648f44b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_194dc594a648f44b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_194DC594A648F44B,
        GROUP_NAME,
        "count_rust_ftp_gopher_news_wais_194dc594a648f44b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_194dc594a648f44b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_194dc594a648f44b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_194dc594a648f44b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_194dc594a648f44b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_194dc594a648f44b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_194dc594a648f44b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_194dc594a648f44b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_194dc594a648f44b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_194dc594a648f44b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_194dc594a648f44b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_194dc594a648f44b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_194dc594a648f44b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_194dc594a648f44b)]
    fn reference_194dc594a648f44b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_194dc594a648f44b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_04d6be2ebca4679f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_04D6BE2EBCA4679F,
        GROUP_NAME,
        "count_pcre_bin_include_libexec_lib_04d6be2ebca4679f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_04d6be2ebca4679f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_04d6be2ebca4679f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_04d6be2ebca4679f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_04d6be2ebca4679f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_04d6be2ebca4679f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_04d6be2ebca4679f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_04d6be2ebca4679f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_04d6be2ebca4679f)]
    #[bench::space_run(args = (8usize), setup = setup_native_04d6be2ebca4679f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_04d6be2ebca4679f)]
    #[bench::alternating(args = (10usize), setup = setup_native_04d6be2ebca4679f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_04d6be2ebca4679f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_04d6be2ebca4679f)]
    fn native_04d6be2ebca4679f(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_04d6be2ebca4679f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04d6be2ebca4679f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04D6BE2EBCA4679F,
        GROUP_NAME,
        "count_rust_bin_include_libexec_lib_04d6be2ebca4679f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04d6be2ebca4679f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04d6be2ebca4679f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04d6be2ebca4679f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04d6be2ebca4679f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04d6be2ebca4679f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04d6be2ebca4679f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04d6be2ebca4679f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04d6be2ebca4679f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04d6be2ebca4679f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04d6be2ebca4679f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04d6be2ebca4679f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04d6be2ebca4679f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04d6be2ebca4679f)]
    fn rust_04d6be2ebca4679f(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04d6be2ebca4679f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04d6be2ebca4679f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04D6BE2EBCA4679F,
        GROUP_NAME,
        "count_rust_bin_include_libexec_lib_04d6be2ebca4679f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04d6be2ebca4679f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04d6be2ebca4679f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04d6be2ebca4679f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04d6be2ebca4679f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04d6be2ebca4679f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04d6be2ebca4679f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04d6be2ebca4679f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04d6be2ebca4679f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04d6be2ebca4679f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04d6be2ebca4679f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04d6be2ebca4679f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04d6be2ebca4679f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04d6be2ebca4679f)]
    fn reference_04d6be2ebca4679f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04d6be2ebca4679f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8f50135989131f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8F50135989131F3,
        GROUP_NAME,
        "count_pcre_char_varchar_text_tinytext_d8f50135989131f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8f50135989131f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8f50135989131f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8f50135989131f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8f50135989131f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8f50135989131f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8f50135989131f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8f50135989131f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8f50135989131f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8f50135989131f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8f50135989131f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8f50135989131f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8f50135989131f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8f50135989131f3)]
    fn native_d8f50135989131f3(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8f50135989131f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8f50135989131f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8F50135989131F3,
        GROUP_NAME,
        "count_rust_char_varchar_text_tinytext_d8f50135989131f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8f50135989131f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8f50135989131f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8f50135989131f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8f50135989131f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8f50135989131f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8f50135989131f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8f50135989131f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8f50135989131f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8f50135989131f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8f50135989131f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8f50135989131f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8f50135989131f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8f50135989131f3)]
    fn rust_d8f50135989131f3(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8f50135989131f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8f50135989131f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8F50135989131F3,
        GROUP_NAME,
        "count_rust_char_varchar_text_tinytext_d8f50135989131f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8f50135989131f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8f50135989131f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8f50135989131f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8f50135989131f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8f50135989131f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8f50135989131f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8f50135989131f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8f50135989131f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8f50135989131f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8f50135989131f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8f50135989131f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8f50135989131f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8f50135989131f3)]
    fn reference_d8f50135989131f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8f50135989131f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b246f83db26058c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B246F83DB26058C5,
        GROUP_NAME,
        "count_pcre_tinytext_text_mediumtext_lon_b246f83db26058c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b246f83db26058c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b246f83db26058c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b246f83db26058c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b246f83db26058c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b246f83db26058c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b246f83db26058c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b246f83db26058c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b246f83db26058c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_b246f83db26058c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b246f83db26058c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_b246f83db26058c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b246f83db26058c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b246f83db26058c5)]
    fn native_b246f83db26058c5(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b246f83db26058c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b246f83db26058c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B246F83DB26058C5,
        GROUP_NAME,
        "count_rust_tinytext_text_mediumtext_lon_b246f83db26058c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b246f83db26058c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b246f83db26058c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b246f83db26058c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b246f83db26058c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b246f83db26058c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b246f83db26058c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b246f83db26058c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b246f83db26058c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b246f83db26058c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b246f83db26058c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b246f83db26058c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b246f83db26058c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b246f83db26058c5)]
    fn rust_b246f83db26058c5(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b246f83db26058c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b246f83db26058c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B246F83DB26058C5,
        GROUP_NAME,
        "count_rust_tinytext_text_mediumtext_lon_b246f83db26058c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b246f83db26058c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b246f83db26058c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b246f83db26058c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b246f83db26058c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b246f83db26058c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b246f83db26058c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b246f83db26058c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b246f83db26058c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b246f83db26058c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b246f83db26058c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b246f83db26058c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b246f83db26058c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b246f83db26058c5)]
    fn reference_b246f83db26058c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b246f83db26058c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d43cc7df5fd9fce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D43CC7DF5FD9FCE,
        GROUP_NAME,
        "count_pcre_date_tinyblob_tinytext_blob_2d43cc7df5fd9fce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d43cc7df5fd9fce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d43cc7df5fd9fce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d43cc7df5fd9fce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d43cc7df5fd9fce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d43cc7df5fd9fce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d43cc7df5fd9fce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d43cc7df5fd9fce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d43cc7df5fd9fce)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d43cc7df5fd9fce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d43cc7df5fd9fce)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d43cc7df5fd9fce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d43cc7df5fd9fce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d43cc7df5fd9fce)]
    fn native_2d43cc7df5fd9fce(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d43cc7df5fd9fce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d43cc7df5fd9fce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D43CC7DF5FD9FCE,
        GROUP_NAME,
        "count_rust_date_tinyblob_tinytext_blob_2d43cc7df5fd9fce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d43cc7df5fd9fce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d43cc7df5fd9fce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d43cc7df5fd9fce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d43cc7df5fd9fce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d43cc7df5fd9fce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d43cc7df5fd9fce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d43cc7df5fd9fce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d43cc7df5fd9fce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d43cc7df5fd9fce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d43cc7df5fd9fce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d43cc7df5fd9fce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d43cc7df5fd9fce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d43cc7df5fd9fce)]
    fn rust_2d43cc7df5fd9fce(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d43cc7df5fd9fce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d43cc7df5fd9fce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D43CC7DF5FD9FCE,
        GROUP_NAME,
        "count_rust_date_tinyblob_tinytext_blob_2d43cc7df5fd9fce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d43cc7df5fd9fce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d43cc7df5fd9fce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d43cc7df5fd9fce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d43cc7df5fd9fce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d43cc7df5fd9fce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d43cc7df5fd9fce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d43cc7df5fd9fce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d43cc7df5fd9fce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d43cc7df5fd9fce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d43cc7df5fd9fce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d43cc7df5fd9fce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d43cc7df5fd9fce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d43cc7df5fd9fce)]
    fn reference_2d43cc7df5fd9fce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d43cc7df5fd9fce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fda6117a215134b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FDA6117A215134B5,
        GROUP_NAME,
        "count_pcre_options_get_head_post_fda6117a215134b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fda6117a215134b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fda6117a215134b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fda6117a215134b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fda6117a215134b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fda6117a215134b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fda6117a215134b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fda6117a215134b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fda6117a215134b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_fda6117a215134b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fda6117a215134b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_fda6117a215134b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fda6117a215134b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fda6117a215134b5)]
    fn native_fda6117a215134b5(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fda6117a215134b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fda6117a215134b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FDA6117A215134B5,
        GROUP_NAME,
        "count_rust_options_get_head_post_fda6117a215134b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fda6117a215134b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fda6117a215134b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fda6117a215134b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fda6117a215134b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fda6117a215134b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fda6117a215134b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fda6117a215134b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fda6117a215134b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fda6117a215134b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fda6117a215134b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fda6117a215134b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fda6117a215134b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fda6117a215134b5)]
    fn rust_fda6117a215134b5(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fda6117a215134b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fda6117a215134b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDA6117A215134B5,
        GROUP_NAME,
        "count_rust_options_get_head_post_fda6117a215134b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fda6117a215134b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fda6117a215134b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fda6117a215134b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fda6117a215134b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fda6117a215134b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fda6117a215134b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fda6117a215134b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fda6117a215134b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fda6117a215134b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fda6117a215134b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fda6117a215134b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fda6117a215134b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fda6117a215134b5)]
    fn reference_fda6117a215134b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fda6117a215134b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c7664be9eeb71a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C7664BE9EEB71A29,
        GROUP_NAME,
        "count_pcre_htcp_htcs_htct_htc_c7664be9eeb71a29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c7664be9eeb71a29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c7664be9eeb71a29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c7664be9eeb71a29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c7664be9eeb71a29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c7664be9eeb71a29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c7664be9eeb71a29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c7664be9eeb71a29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c7664be9eeb71a29)]
    #[bench::space_run(args = (8usize), setup = setup_native_c7664be9eeb71a29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c7664be9eeb71a29)]
    #[bench::alternating(args = (10usize), setup = setup_native_c7664be9eeb71a29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c7664be9eeb71a29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c7664be9eeb71a29)]
    fn native_c7664be9eeb71a29(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c7664be9eeb71a29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7664be9eeb71a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7664BE9EEB71A29,
        GROUP_NAME,
        "count_rust_htcp_htcs_htct_htc_c7664be9eeb71a29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7664be9eeb71a29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7664be9eeb71a29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7664be9eeb71a29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7664be9eeb71a29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7664be9eeb71a29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7664be9eeb71a29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7664be9eeb71a29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7664be9eeb71a29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7664be9eeb71a29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7664be9eeb71a29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7664be9eeb71a29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7664be9eeb71a29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7664be9eeb71a29)]
    fn rust_c7664be9eeb71a29(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7664be9eeb71a29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7664be9eeb71a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7664BE9EEB71A29,
        GROUP_NAME,
        "count_rust_htcp_htcs_htct_htc_c7664be9eeb71a29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7664be9eeb71a29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7664be9eeb71a29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7664be9eeb71a29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7664be9eeb71a29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7664be9eeb71a29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7664be9eeb71a29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7664be9eeb71a29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7664be9eeb71a29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7664be9eeb71a29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7664be9eeb71a29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7664be9eeb71a29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7664be9eeb71a29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7664be9eeb71a29)]
    fn reference_c7664be9eeb71a29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7664be9eeb71a29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d77722782dc34af6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D77722782DC34AF6,
        GROUP_NAME,
        "count_pcre_netf_noki_nzph_o2_d77722782dc34af6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d77722782dc34af6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d77722782dc34af6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d77722782dc34af6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d77722782dc34af6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d77722782dc34af6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d77722782dc34af6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d77722782dc34af6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d77722782dc34af6)]
    #[bench::space_run(args = (8usize), setup = setup_native_d77722782dc34af6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d77722782dc34af6)]
    #[bench::alternating(args = (10usize), setup = setup_native_d77722782dc34af6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d77722782dc34af6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d77722782dc34af6)]
    fn native_d77722782dc34af6(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d77722782dc34af6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d77722782dc34af6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D77722782DC34AF6,
        GROUP_NAME,
        "count_rust_netf_noki_nzph_o2_d77722782dc34af6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d77722782dc34af6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d77722782dc34af6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d77722782dc34af6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d77722782dc34af6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d77722782dc34af6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d77722782dc34af6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d77722782dc34af6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d77722782dc34af6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d77722782dc34af6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d77722782dc34af6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d77722782dc34af6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d77722782dc34af6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d77722782dc34af6)]
    fn rust_d77722782dc34af6(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d77722782dc34af6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d77722782dc34af6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D77722782DC34AF6,
        GROUP_NAME,
        "count_rust_netf_noki_nzph_o2_d77722782dc34af6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d77722782dc34af6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d77722782dc34af6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d77722782dc34af6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d77722782dc34af6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d77722782dc34af6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d77722782dc34af6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d77722782dc34af6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d77722782dc34af6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d77722782dc34af6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d77722782dc34af6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d77722782dc34af6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d77722782dc34af6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d77722782dc34af6)]
    fn reference_d77722782dc34af6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d77722782dc34af6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca3080d337305723(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA3080D337305723,
        GROUP_NAME,
        "count_rust_x20_x7e_sh_nc_ca3080d337305723"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca3080d337305723)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca3080d337305723)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca3080d337305723)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca3080d337305723)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca3080d337305723)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca3080d337305723)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca3080d337305723)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca3080d337305723)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca3080d337305723)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca3080d337305723)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca3080d337305723)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca3080d337305723)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca3080d337305723)]
    fn rust_ca3080d337305723(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca3080d337305723"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca3080d337305723(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA3080D337305723,
        GROUP_NAME,
        "count_rust_x20_x7e_sh_nc_ca3080d337305723"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca3080d337305723)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca3080d337305723)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca3080d337305723)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca3080d337305723)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca3080d337305723)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca3080d337305723)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca3080d337305723)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca3080d337305723)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca3080d337305723)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca3080d337305723)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca3080d337305723)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca3080d337305723)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca3080d337305723)]
    fn reference_ca3080d337305723(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca3080d337305723"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ac246fc48f76752(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5AC246FC48F76752,
        GROUP_NAME,
        "count_pcre_a_za_z_2_5ac246fc48f76752"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ac246fc48f76752)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ac246fc48f76752)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ac246fc48f76752)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ac246fc48f76752)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ac246fc48f76752)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ac246fc48f76752)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ac246fc48f76752)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ac246fc48f76752)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ac246fc48f76752)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ac246fc48f76752)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ac246fc48f76752)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ac246fc48f76752)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ac246fc48f76752)]
    fn native_5ac246fc48f76752(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ac246fc48f76752"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ac246fc48f76752(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5AC246FC48F76752,
        GROUP_NAME,
        "count_rust_a_za_z_2_5ac246fc48f76752"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ac246fc48f76752)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ac246fc48f76752)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ac246fc48f76752)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ac246fc48f76752)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ac246fc48f76752)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ac246fc48f76752)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ac246fc48f76752)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ac246fc48f76752)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ac246fc48f76752)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ac246fc48f76752)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ac246fc48f76752)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ac246fc48f76752)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ac246fc48f76752)]
    fn rust_5ac246fc48f76752(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ac246fc48f76752"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ac246fc48f76752(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AC246FC48F76752,
        GROUP_NAME,
        "count_rust_a_za_z_2_5ac246fc48f76752"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ac246fc48f76752)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ac246fc48f76752)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ac246fc48f76752)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ac246fc48f76752)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ac246fc48f76752)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ac246fc48f76752)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ac246fc48f76752)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ac246fc48f76752)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ac246fc48f76752)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ac246fc48f76752)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ac246fc48f76752)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ac246fc48f76752)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ac246fc48f76752)]
    fn reference_5ac246fc48f76752(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ac246fc48f76752"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_547d712425839023(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_547D712425839023,
        GROUP_NAME,
        "count_rust_a_js_html_css_547d712425839023"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_547d712425839023)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_547d712425839023)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_547d712425839023)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_547d712425839023)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_547d712425839023)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_547d712425839023)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_547d712425839023)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_547d712425839023)]
    #[bench::space_run(args = (8usize), setup = setup_rust_547d712425839023)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_547d712425839023)]
    #[bench::alternating(args = (10usize), setup = setup_rust_547d712425839023)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_547d712425839023)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_547d712425839023)]
    fn rust_547d712425839023(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_547d712425839023"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_547d712425839023(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_547D712425839023,
        GROUP_NAME,
        "count_rust_a_js_html_css_547d712425839023"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_547d712425839023)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_547d712425839023)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_547d712425839023)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_547d712425839023)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_547d712425839023)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_547d712425839023)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_547d712425839023)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_547d712425839023)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_547d712425839023)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_547d712425839023)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_547d712425839023)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_547d712425839023)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_547d712425839023)]
    fn reference_547d712425839023(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_547d712425839023"
        );
        std::hint::black_box(result)
    }
    fn setup_native_601113889f09f310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_601113889F09F310,
        GROUP_NAME,
        "count_pcre_0_9_thumb_jpg_601113889f09f310"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_601113889f09f310)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_601113889f09f310)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_601113889f09f310)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_601113889f09f310)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_601113889f09f310)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_601113889f09f310)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_601113889f09f310)]
    #[bench::zero_run(args = (7usize), setup = setup_native_601113889f09f310)]
    #[bench::space_run(args = (8usize), setup = setup_native_601113889f09f310)]
    #[bench::newline_run(args = (9usize), setup = setup_native_601113889f09f310)]
    #[bench::alternating(args = (10usize), setup = setup_native_601113889f09f310)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_601113889f09f310)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_601113889f09f310)]
    fn native_601113889f09f310(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_601113889f09f310"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_601113889f09f310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_601113889F09F310,
        GROUP_NAME,
        "count_rust_0_9_thumb_jpg_601113889f09f310"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_601113889f09f310)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_601113889f09f310)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_601113889f09f310)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_601113889f09f310)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_601113889f09f310)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_601113889f09f310)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_601113889f09f310)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_601113889f09f310)]
    #[bench::space_run(args = (8usize), setup = setup_rust_601113889f09f310)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_601113889f09f310)]
    #[bench::alternating(args = (10usize), setup = setup_rust_601113889f09f310)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_601113889f09f310)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_601113889f09f310)]
    fn rust_601113889f09f310(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_601113889f09f310"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_601113889f09f310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_601113889F09F310,
        GROUP_NAME,
        "count_rust_0_9_thumb_jpg_601113889f09f310"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_601113889f09f310)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_601113889f09f310)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_601113889f09f310)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_601113889f09f310)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_601113889f09f310)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_601113889f09f310)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_601113889f09f310)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_601113889f09f310)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_601113889f09f310)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_601113889f09f310)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_601113889f09f310)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_601113889f09f310)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_601113889f09f310)]
    fn reference_601113889f09f310(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_601113889f09f310"
        );
        std::hint::black_box(result)
    }
    fn setup_native_00eecebbfa97fc0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_00EECEBBFA97FC0E,
        GROUP_NAME,
        "count_pcre_http_https_nt_dev_00eecebbfa97fc0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_00eecebbfa97fc0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_00eecebbfa97fc0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_00eecebbfa97fc0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_00eecebbfa97fc0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_00eecebbfa97fc0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_00eecebbfa97fc0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_00eecebbfa97fc0e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_00eecebbfa97fc0e)]
    #[bench::space_run(args = (8usize), setup = setup_native_00eecebbfa97fc0e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_00eecebbfa97fc0e)]
    #[bench::alternating(args = (10usize), setup = setup_native_00eecebbfa97fc0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_00eecebbfa97fc0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_00eecebbfa97fc0e)]
    fn native_00eecebbfa97fc0e(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_00eecebbfa97fc0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00eecebbfa97fc0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_00EECEBBFA97FC0E,
        GROUP_NAME,
        "count_rust_http_https_nt_dev_00eecebbfa97fc0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_00eecebbfa97fc0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00eecebbfa97fc0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00eecebbfa97fc0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00eecebbfa97fc0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00eecebbfa97fc0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00eecebbfa97fc0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00eecebbfa97fc0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00eecebbfa97fc0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00eecebbfa97fc0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00eecebbfa97fc0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00eecebbfa97fc0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00eecebbfa97fc0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00eecebbfa97fc0e)]
    fn rust_00eecebbfa97fc0e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00eecebbfa97fc0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00eecebbfa97fc0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00EECEBBFA97FC0E,
        GROUP_NAME,
        "count_rust_http_https_nt_dev_00eecebbfa97fc0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00eecebbfa97fc0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00eecebbfa97fc0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00eecebbfa97fc0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00eecebbfa97fc0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00eecebbfa97fc0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00eecebbfa97fc0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00eecebbfa97fc0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00eecebbfa97fc0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00eecebbfa97fc0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00eecebbfa97fc0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00eecebbfa97fc0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00eecebbfa97fc0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00eecebbfa97fc0e)]
    fn reference_00eecebbfa97fc0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00eecebbfa97fc0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a94de0243b977f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A94DE0243B977F0,
        GROUP_NAME,
        "count_rust_a_0_1_9_3a94de0243b977f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a94de0243b977f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a94de0243b977f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a94de0243b977f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a94de0243b977f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a94de0243b977f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a94de0243b977f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a94de0243b977f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a94de0243b977f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a94de0243b977f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a94de0243b977f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a94de0243b977f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a94de0243b977f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a94de0243b977f0)]
    fn rust_3a94de0243b977f0(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a94de0243b977f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a94de0243b977f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A94DE0243B977F0,
        GROUP_NAME,
        "count_rust_a_0_1_9_3a94de0243b977f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a94de0243b977f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a94de0243b977f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a94de0243b977f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a94de0243b977f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a94de0243b977f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a94de0243b977f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a94de0243b977f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a94de0243b977f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a94de0243b977f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a94de0243b977f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a94de0243b977f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a94de0243b977f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a94de0243b977f0)]
    fn reference_3a94de0243b977f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a94de0243b977f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7fa78d5e3e2c3b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7FA78D5E3E2C3B7,
        GROUP_NAME,
        "count_pcre_0_9a_f_3_a7fa78d5e3e2c3b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7fa78d5e3e2c3b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7fa78d5e3e2c3b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7fa78d5e3e2c3b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7fa78d5e3e2c3b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7fa78d5e3e2c3b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7fa78d5e3e2c3b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7fa78d5e3e2c3b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7fa78d5e3e2c3b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7fa78d5e3e2c3b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7fa78d5e3e2c3b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7fa78d5e3e2c3b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7fa78d5e3e2c3b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7fa78d5e3e2c3b7)]
    fn native_a7fa78d5e3e2c3b7(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7fa78d5e3e2c3b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7fa78d5e3e2c3b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7FA78D5E3E2C3B7,
        GROUP_NAME,
        "count_rust_0_9a_f_3_a7fa78d5e3e2c3b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7fa78d5e3e2c3b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7fa78d5e3e2c3b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7fa78d5e3e2c3b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7fa78d5e3e2c3b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7fa78d5e3e2c3b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7fa78d5e3e2c3b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7fa78d5e3e2c3b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7fa78d5e3e2c3b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7fa78d5e3e2c3b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7fa78d5e3e2c3b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7fa78d5e3e2c3b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7fa78d5e3e2c3b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7fa78d5e3e2c3b7)]
    fn rust_a7fa78d5e3e2c3b7(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7fa78d5e3e2c3b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7fa78d5e3e2c3b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7FA78D5E3E2C3B7,
        GROUP_NAME,
        "count_rust_0_9a_f_3_a7fa78d5e3e2c3b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7fa78d5e3e2c3b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7fa78d5e3e2c3b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7fa78d5e3e2c3b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7fa78d5e3e2c3b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7fa78d5e3e2c3b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7fa78d5e3e2c3b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7fa78d5e3e2c3b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7fa78d5e3e2c3b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7fa78d5e3e2c3b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7fa78d5e3e2c3b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7fa78d5e3e2c3b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7fa78d5e3e2c3b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7fa78d5e3e2c3b7)]
    fn reference_a7fa78d5e3e2c3b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7fa78d5e3e2c3b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9ad1610c36775dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9AD1610C36775DAB,
        GROUP_NAME,
        "count_pcre_0_1_9_0_9ad1610c36775dab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9ad1610c36775dab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9ad1610c36775dab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9ad1610c36775dab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9ad1610c36775dab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9ad1610c36775dab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9ad1610c36775dab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9ad1610c36775dab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9ad1610c36775dab)]
    #[bench::space_run(args = (8usize), setup = setup_native_9ad1610c36775dab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9ad1610c36775dab)]
    #[bench::alternating(args = (10usize), setup = setup_native_9ad1610c36775dab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9ad1610c36775dab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9ad1610c36775dab)]
    fn native_9ad1610c36775dab(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9ad1610c36775dab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ad1610c36775dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9AD1610C36775DAB,
        GROUP_NAME,
        "count_rust_0_1_9_0_9ad1610c36775dab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ad1610c36775dab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ad1610c36775dab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ad1610c36775dab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ad1610c36775dab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ad1610c36775dab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ad1610c36775dab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ad1610c36775dab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ad1610c36775dab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ad1610c36775dab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ad1610c36775dab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ad1610c36775dab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ad1610c36775dab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ad1610c36775dab)]
    fn rust_9ad1610c36775dab(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ad1610c36775dab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ad1610c36775dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AD1610C36775DAB,
        GROUP_NAME,
        "count_rust_0_1_9_0_9ad1610c36775dab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ad1610c36775dab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ad1610c36775dab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ad1610c36775dab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ad1610c36775dab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ad1610c36775dab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ad1610c36775dab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ad1610c36775dab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ad1610c36775dab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ad1610c36775dab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ad1610c36775dab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ad1610c36775dab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ad1610c36775dab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ad1610c36775dab)]
    fn reference_9ad1610c36775dab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ad1610c36775dab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8fbe3cdbe840ab4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8FBE3CDBE840AB4,
        GROUP_NAME,
        "count_rust_a_tiny_medium_long_c8fbe3cdbe840ab4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8fbe3cdbe840ab4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8fbe3cdbe840ab4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8fbe3cdbe840ab4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8fbe3cdbe840ab4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8fbe3cdbe840ab4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8fbe3cdbe840ab4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8fbe3cdbe840ab4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8fbe3cdbe840ab4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8fbe3cdbe840ab4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8fbe3cdbe840ab4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8fbe3cdbe840ab4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8fbe3cdbe840ab4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8fbe3cdbe840ab4)]
    fn rust_c8fbe3cdbe840ab4(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8fbe3cdbe840ab4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8fbe3cdbe840ab4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8FBE3CDBE840AB4,
        GROUP_NAME,
        "count_rust_a_tiny_medium_long_c8fbe3cdbe840ab4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8fbe3cdbe840ab4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8fbe3cdbe840ab4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8fbe3cdbe840ab4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8fbe3cdbe840ab4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8fbe3cdbe840ab4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8fbe3cdbe840ab4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8fbe3cdbe840ab4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8fbe3cdbe840ab4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8fbe3cdbe840ab4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8fbe3cdbe840ab4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8fbe3cdbe840ab4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8fbe3cdbe840ab4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8fbe3cdbe840ab4)]
    fn reference_c8fbe3cdbe840ab4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8fbe3cdbe840ab4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98d9973b3b0e1aa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98D9973B3B0E1AA7,
        GROUP_NAME,
        "count_rust_0_9_exists_recent_98d9973b3b0e1aa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98d9973b3b0e1aa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98d9973b3b0e1aa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98d9973b3b0e1aa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98d9973b3b0e1aa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98d9973b3b0e1aa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98d9973b3b0e1aa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98d9973b3b0e1aa7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98d9973b3b0e1aa7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98d9973b3b0e1aa7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98d9973b3b0e1aa7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98d9973b3b0e1aa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98d9973b3b0e1aa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98d9973b3b0e1aa7)]
    fn rust_98d9973b3b0e1aa7(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98d9973b3b0e1aa7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98d9973b3b0e1aa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98D9973B3B0E1AA7,
        GROUP_NAME,
        "count_rust_0_9_exists_recent_98d9973b3b0e1aa7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98d9973b3b0e1aa7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98d9973b3b0e1aa7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98d9973b3b0e1aa7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98d9973b3b0e1aa7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98d9973b3b0e1aa7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98d9973b3b0e1aa7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98d9973b3b0e1aa7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98d9973b3b0e1aa7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98d9973b3b0e1aa7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98d9973b3b0e1aa7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98d9973b3b0e1aa7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98d9973b3b0e1aa7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98d9973b3b0e1aa7)]
    fn reference_98d9973b3b0e1aa7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98d9973b3b0e1aa7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d2193a95b4ecd153(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2193A95B4ECD153,
        GROUP_NAME,
        "count_pcre_ipv6_0_9a_f_d2193a95b4ecd153"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2193a95b4ecd153)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2193a95b4ecd153)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2193a95b4ecd153)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2193a95b4ecd153)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2193a95b4ecd153)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2193a95b4ecd153)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2193a95b4ecd153)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2193a95b4ecd153)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2193a95b4ecd153)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2193a95b4ecd153)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2193a95b4ecd153)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2193a95b4ecd153)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2193a95b4ecd153)]
    fn native_d2193a95b4ecd153(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2193a95b4ecd153"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2193a95b4ecd153(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2193A95B4ECD153,
        GROUP_NAME,
        "count_rust_ipv6_0_9a_f_d2193a95b4ecd153"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2193a95b4ecd153)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2193a95b4ecd153)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2193a95b4ecd153)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2193a95b4ecd153)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2193a95b4ecd153)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2193a95b4ecd153)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2193a95b4ecd153)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2193a95b4ecd153)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2193a95b4ecd153)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2193a95b4ecd153)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2193a95b4ecd153)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2193a95b4ecd153)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2193a95b4ecd153)]
    fn rust_d2193a95b4ecd153(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2193a95b4ecd153"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2193a95b4ecd153(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2193A95B4ECD153,
        GROUP_NAME,
        "count_rust_ipv6_0_9a_f_d2193a95b4ecd153"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2193a95b4ecd153)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2193a95b4ecd153)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2193a95b4ecd153)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2193a95b4ecd153)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2193a95b4ecd153)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2193a95b4ecd153)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2193a95b4ecd153)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2193a95b4ecd153)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2193a95b4ecd153)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2193a95b4ecd153)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2193a95b4ecd153)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2193a95b4ecd153)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2193a95b4ecd153)]
    fn reference_d2193a95b4ecd153(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2193a95b4ecd153"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44fc35df28952f33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44FC35DF28952F33,
        GROUP_NAME,
        "count_pcre_a_a_fa_f0_44fc35df28952f33"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44fc35df28952f33)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44fc35df28952f33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44fc35df28952f33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44fc35df28952f33)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44fc35df28952f33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44fc35df28952f33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44fc35df28952f33)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44fc35df28952f33)]
    #[bench::space_run(args = (8usize), setup = setup_native_44fc35df28952f33)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44fc35df28952f33)]
    #[bench::alternating(args = (10usize), setup = setup_native_44fc35df28952f33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44fc35df28952f33)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44fc35df28952f33)]
    fn native_44fc35df28952f33(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44fc35df28952f33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44fc35df28952f33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44FC35DF28952F33,
        GROUP_NAME,
        "count_rust_a_a_fa_f0_44fc35df28952f33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44fc35df28952f33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44fc35df28952f33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44fc35df28952f33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44fc35df28952f33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44fc35df28952f33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44fc35df28952f33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44fc35df28952f33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44fc35df28952f33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44fc35df28952f33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44fc35df28952f33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44fc35df28952f33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44fc35df28952f33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44fc35df28952f33)]
    fn rust_44fc35df28952f33(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44fc35df28952f33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44fc35df28952f33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44FC35DF28952F33,
        GROUP_NAME,
        "count_rust_a_a_fa_f0_44fc35df28952f33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44fc35df28952f33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44fc35df28952f33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44fc35df28952f33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44fc35df28952f33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44fc35df28952f33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44fc35df28952f33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44fc35df28952f33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44fc35df28952f33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44fc35df28952f33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44fc35df28952f33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44fc35df28952f33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44fc35df28952f33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44fc35df28952f33)]
    fn reference_44fc35df28952f33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44fc35df28952f33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c65ea170c2d29b70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C65EA170C2D29B70,
        GROUP_NAME,
        "count_pcre_0_9a_fa_f_c65ea170c2d29b70"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c65ea170c2d29b70)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c65ea170c2d29b70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c65ea170c2d29b70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c65ea170c2d29b70)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c65ea170c2d29b70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c65ea170c2d29b70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c65ea170c2d29b70)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c65ea170c2d29b70)]
    #[bench::space_run(args = (8usize), setup = setup_native_c65ea170c2d29b70)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c65ea170c2d29b70)]
    #[bench::alternating(args = (10usize), setup = setup_native_c65ea170c2d29b70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c65ea170c2d29b70)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c65ea170c2d29b70)]
    fn native_c65ea170c2d29b70(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c65ea170c2d29b70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c65ea170c2d29b70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C65EA170C2D29B70,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_c65ea170c2d29b70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c65ea170c2d29b70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c65ea170c2d29b70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c65ea170c2d29b70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c65ea170c2d29b70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c65ea170c2d29b70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c65ea170c2d29b70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c65ea170c2d29b70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c65ea170c2d29b70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c65ea170c2d29b70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c65ea170c2d29b70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c65ea170c2d29b70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c65ea170c2d29b70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c65ea170c2d29b70)]
    fn rust_c65ea170c2d29b70(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c65ea170c2d29b70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c65ea170c2d29b70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C65EA170C2D29B70,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_c65ea170c2d29b70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c65ea170c2d29b70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c65ea170c2d29b70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c65ea170c2d29b70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c65ea170c2d29b70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c65ea170c2d29b70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c65ea170c2d29b70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c65ea170c2d29b70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c65ea170c2d29b70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c65ea170c2d29b70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c65ea170c2d29b70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c65ea170c2d29b70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c65ea170c2d29b70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c65ea170c2d29b70)]
    fn reference_c65ea170c2d29b70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c65ea170c2d29b70"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9dac0e28510b8238(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9DAC0E28510B8238,
        GROUP_NAME,
        "count_pcre_iterator_aggregate_9dac0e28510b8238"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9dac0e28510b8238)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9dac0e28510b8238)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9dac0e28510b8238)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9dac0e28510b8238)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9dac0e28510b8238)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9dac0e28510b8238)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9dac0e28510b8238)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9dac0e28510b8238)]
    #[bench::space_run(args = (8usize), setup = setup_native_9dac0e28510b8238)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9dac0e28510b8238)]
    #[bench::alternating(args = (10usize), setup = setup_native_9dac0e28510b8238)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9dac0e28510b8238)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9dac0e28510b8238)]
    fn native_9dac0e28510b8238(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9dac0e28510b8238"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9dac0e28510b8238(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DAC0E28510B8238,
        GROUP_NAME,
        "count_rust_iterator_aggregate_9dac0e28510b8238"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9dac0e28510b8238)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9dac0e28510b8238)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9dac0e28510b8238)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9dac0e28510b8238)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9dac0e28510b8238)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9dac0e28510b8238)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9dac0e28510b8238)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9dac0e28510b8238)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9dac0e28510b8238)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9dac0e28510b8238)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9dac0e28510b8238)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9dac0e28510b8238)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9dac0e28510b8238)]
    fn rust_9dac0e28510b8238(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9dac0e28510b8238"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9dac0e28510b8238(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DAC0E28510B8238,
        GROUP_NAME,
        "count_rust_iterator_aggregate_9dac0e28510b8238"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9dac0e28510b8238)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9dac0e28510b8238)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9dac0e28510b8238)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9dac0e28510b8238)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9dac0e28510b8238)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9dac0e28510b8238)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9dac0e28510b8238)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9dac0e28510b8238)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9dac0e28510b8238)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9dac0e28510b8238)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9dac0e28510b8238)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9dac0e28510b8238)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9dac0e28510b8238)]
    fn reference_9dac0e28510b8238(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9dac0e28510b8238"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1afa83866745348a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1AFA83866745348A,
        GROUP_NAME,
        "count_pcre_this_1afa83866745348a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1afa83866745348a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1afa83866745348a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1afa83866745348a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1afa83866745348a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1afa83866745348a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1afa83866745348a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1afa83866745348a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1afa83866745348a)]
    #[bench::space_run(args = (8usize), setup = setup_native_1afa83866745348a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1afa83866745348a)]
    #[bench::alternating(args = (10usize), setup = setup_native_1afa83866745348a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1afa83866745348a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1afa83866745348a)]
    fn native_1afa83866745348a(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1afa83866745348a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1afa83866745348a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1AFA83866745348A, GROUP_NAME, "count_rust_this_1afa83866745348a")]
    #[bench::empty(args = (0usize), setup = setup_rust_1afa83866745348a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1afa83866745348a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1afa83866745348a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1afa83866745348a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1afa83866745348a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1afa83866745348a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1afa83866745348a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1afa83866745348a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1afa83866745348a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1afa83866745348a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1afa83866745348a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1afa83866745348a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1afa83866745348a)]
    fn rust_1afa83866745348a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1afa83866745348a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1afa83866745348a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AFA83866745348A,
        GROUP_NAME,
        "count_rust_this_1afa83866745348a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1afa83866745348a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1afa83866745348a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1afa83866745348a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1afa83866745348a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1afa83866745348a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1afa83866745348a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1afa83866745348a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1afa83866745348a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1afa83866745348a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1afa83866745348a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1afa83866745348a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1afa83866745348a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1afa83866745348a)]
    fn reference_1afa83866745348a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1afa83866745348a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7818c28dfbb5dd26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7818C28DFBB5DD26,
        GROUP_NAME,
        "count_pcre_level_10_0_9_7818c28dfbb5dd26"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7818c28dfbb5dd26)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7818c28dfbb5dd26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7818c28dfbb5dd26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7818c28dfbb5dd26)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7818c28dfbb5dd26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7818c28dfbb5dd26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7818c28dfbb5dd26)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7818c28dfbb5dd26)]
    #[bench::space_run(args = (8usize), setup = setup_native_7818c28dfbb5dd26)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7818c28dfbb5dd26)]
    #[bench::alternating(args = (10usize), setup = setup_native_7818c28dfbb5dd26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7818c28dfbb5dd26)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7818c28dfbb5dd26)]
    fn native_7818c28dfbb5dd26(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7818c28dfbb5dd26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7818c28dfbb5dd26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7818C28DFBB5DD26,
        GROUP_NAME,
        "count_rust_level_10_0_9_7818c28dfbb5dd26"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7818c28dfbb5dd26)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7818c28dfbb5dd26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7818c28dfbb5dd26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7818c28dfbb5dd26)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7818c28dfbb5dd26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7818c28dfbb5dd26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7818c28dfbb5dd26)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7818c28dfbb5dd26)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7818c28dfbb5dd26)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7818c28dfbb5dd26)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7818c28dfbb5dd26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7818c28dfbb5dd26)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7818c28dfbb5dd26)]
    fn rust_7818c28dfbb5dd26(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7818c28dfbb5dd26"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7818c28dfbb5dd26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7818C28DFBB5DD26,
        GROUP_NAME,
        "count_rust_level_10_0_9_7818c28dfbb5dd26"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7818c28dfbb5dd26)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7818c28dfbb5dd26)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7818c28dfbb5dd26)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7818c28dfbb5dd26)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7818c28dfbb5dd26)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7818c28dfbb5dd26)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7818c28dfbb5dd26)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7818c28dfbb5dd26)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7818c28dfbb5dd26)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7818c28dfbb5dd26)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7818c28dfbb5dd26)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7818c28dfbb5dd26)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7818c28dfbb5dd26)]
    fn reference_7818c28dfbb5dd26(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7818c28dfbb5dd26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_824625d2384ea9a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_824625D2384EA9A0,
        GROUP_NAME,
        "count_rust_i_mingw_32_64_824625d2384ea9a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_824625d2384ea9a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_824625d2384ea9a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_824625d2384ea9a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_824625d2384ea9a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_824625d2384ea9a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_824625d2384ea9a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_824625d2384ea9a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_824625d2384ea9a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_824625d2384ea9a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_824625d2384ea9a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_824625d2384ea9a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_824625d2384ea9a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_824625d2384ea9a0)]
    fn rust_824625d2384ea9a0(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_824625d2384ea9a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_824625d2384ea9a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_824625D2384EA9A0,
        GROUP_NAME,
        "count_rust_i_mingw_32_64_824625d2384ea9a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_824625d2384ea9a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_824625d2384ea9a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_824625d2384ea9a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_824625d2384ea9a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_824625d2384ea9a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_824625d2384ea9a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_824625d2384ea9a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_824625d2384ea9a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_824625d2384ea9a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_824625d2384ea9a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_824625d2384ea9a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_824625d2384ea9a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_824625d2384ea9a0)]
    fn reference_824625d2384ea9a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_824625d2384ea9a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b49411c9227cd76d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B49411C9227CD76D,
        GROUP_NAME,
        "count_rust_ok_preauth_b49411c9227cd76d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b49411c9227cd76d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b49411c9227cd76d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b49411c9227cd76d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b49411c9227cd76d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b49411c9227cd76d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b49411c9227cd76d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b49411c9227cd76d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b49411c9227cd76d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b49411c9227cd76d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b49411c9227cd76d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b49411c9227cd76d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b49411c9227cd76d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b49411c9227cd76d)]
    fn rust_b49411c9227cd76d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b49411c9227cd76d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b49411c9227cd76d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B49411C9227CD76D,
        GROUP_NAME,
        "count_rust_ok_preauth_b49411c9227cd76d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b49411c9227cd76d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b49411c9227cd76d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b49411c9227cd76d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b49411c9227cd76d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b49411c9227cd76d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b49411c9227cd76d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b49411c9227cd76d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b49411c9227cd76d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b49411c9227cd76d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b49411c9227cd76d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b49411c9227cd76d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b49411c9227cd76d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b49411c9227cd76d)]
    fn reference_b49411c9227cd76d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b49411c9227cd76d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc3ba6ee98580b93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC3BA6EE98580B93,
        GROUP_NAME,
        "count_rust_text_css_plain_fc3ba6ee98580b93"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc3ba6ee98580b93)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc3ba6ee98580b93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc3ba6ee98580b93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc3ba6ee98580b93)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc3ba6ee98580b93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc3ba6ee98580b93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc3ba6ee98580b93)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc3ba6ee98580b93)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc3ba6ee98580b93)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc3ba6ee98580b93)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc3ba6ee98580b93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc3ba6ee98580b93)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc3ba6ee98580b93)]
    fn rust_fc3ba6ee98580b93(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc3ba6ee98580b93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc3ba6ee98580b93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC3BA6EE98580B93,
        GROUP_NAME,
        "count_rust_text_css_plain_fc3ba6ee98580b93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc3ba6ee98580b93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc3ba6ee98580b93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc3ba6ee98580b93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc3ba6ee98580b93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc3ba6ee98580b93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc3ba6ee98580b93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc3ba6ee98580b93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc3ba6ee98580b93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc3ba6ee98580b93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc3ba6ee98580b93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc3ba6ee98580b93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc3ba6ee98580b93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc3ba6ee98580b93)]
    fn reference_fc3ba6ee98580b93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc3ba6ee98580b93"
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
                criterion::BenchmarkId::new(RUST_03DCDDFD0AFE8448.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03dcddfd0afe8448(regime);
                    bencher.iter(|| rust_03dcddfd0afe8448(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03DCDDFD0AFE8448.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03dcddfd0afe8448(regime);
                    bencher.iter(|| reference_03dcddfd0afe8448(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0BD25ADD48E70625.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0bd25add48e70625(regime);
                    bencher.iter(|| native_0bd25add48e70625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BD25ADD48E70625.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bd25add48e70625(regime);
                    bencher.iter(|| rust_0bd25add48e70625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BD25ADD48E70625.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bd25add48e70625(regime);
                    bencher.iter(|| reference_0bd25add48e70625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6FB3B435996AF6D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6fb3b435996af6d3(regime);
                    bencher.iter(|| native_6fb3b435996af6d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FB3B435996AF6D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6fb3b435996af6d3(regime);
                    bencher.iter(|| rust_6fb3b435996af6d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FB3B435996AF6D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6fb3b435996af6d3(regime);
                    bencher.iter(|| reference_6fb3b435996af6d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C2E29DF21F12E94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c2e29df21f12e94(regime);
                    bencher.iter(|| native_6c2e29df21f12e94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C2E29DF21F12E94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c2e29df21f12e94(regime);
                    bencher.iter(|| rust_6c2e29df21f12e94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C2E29DF21F12E94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c2e29df21f12e94(regime);
                    bencher.iter(|| reference_6c2e29df21f12e94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5EB37F7D34A84310.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5eb37f7d34a84310(regime);
                    bencher.iter(|| native_5eb37f7d34a84310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EB37F7D34A84310.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5eb37f7d34a84310(regime);
                    bencher.iter(|| rust_5eb37f7d34a84310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EB37F7D34A84310.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5eb37f7d34a84310(regime);
                    bencher.iter(|| reference_5eb37f7d34a84310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_194DC594A648F44B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_194dc594a648f44b(regime);
                    bencher.iter(|| native_194dc594a648f44b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_194DC594A648F44B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_194dc594a648f44b(regime);
                    bencher.iter(|| rust_194dc594a648f44b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_194DC594A648F44B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_194dc594a648f44b(regime);
                    bencher.iter(|| reference_194dc594a648f44b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_04D6BE2EBCA4679F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_04d6be2ebca4679f(regime);
                    bencher.iter(|| native_04d6be2ebca4679f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04D6BE2EBCA4679F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04d6be2ebca4679f(regime);
                    bencher.iter(|| rust_04d6be2ebca4679f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04D6BE2EBCA4679F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04d6be2ebca4679f(regime);
                    bencher.iter(|| reference_04d6be2ebca4679f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8F50135989131F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8f50135989131f3(regime);
                    bencher.iter(|| native_d8f50135989131f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8F50135989131F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8f50135989131f3(regime);
                    bencher.iter(|| rust_d8f50135989131f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8F50135989131F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8f50135989131f3(regime);
                    bencher.iter(|| reference_d8f50135989131f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B246F83DB26058C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b246f83db26058c5(regime);
                    bencher.iter(|| native_b246f83db26058c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B246F83DB26058C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b246f83db26058c5(regime);
                    bencher.iter(|| rust_b246f83db26058c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B246F83DB26058C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b246f83db26058c5(regime);
                    bencher.iter(|| reference_b246f83db26058c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D43CC7DF5FD9FCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d43cc7df5fd9fce(regime);
                    bencher.iter(|| native_2d43cc7df5fd9fce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D43CC7DF5FD9FCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d43cc7df5fd9fce(regime);
                    bencher.iter(|| rust_2d43cc7df5fd9fce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D43CC7DF5FD9FCE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d43cc7df5fd9fce(regime);
                    bencher.iter(|| reference_2d43cc7df5fd9fce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FDA6117A215134B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fda6117a215134b5(regime);
                    bencher.iter(|| native_fda6117a215134b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDA6117A215134B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fda6117a215134b5(regime);
                    bencher.iter(|| rust_fda6117a215134b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDA6117A215134B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fda6117a215134b5(regime);
                    bencher.iter(|| reference_fda6117a215134b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C7664BE9EEB71A29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c7664be9eeb71a29(regime);
                    bencher.iter(|| native_c7664be9eeb71a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7664BE9EEB71A29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7664be9eeb71a29(regime);
                    bencher.iter(|| rust_c7664be9eeb71a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7664BE9EEB71A29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7664be9eeb71a29(regime);
                    bencher.iter(|| reference_c7664be9eeb71a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D77722782DC34AF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d77722782dc34af6(regime);
                    bencher.iter(|| native_d77722782dc34af6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D77722782DC34AF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d77722782dc34af6(regime);
                    bencher.iter(|| rust_d77722782dc34af6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D77722782DC34AF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d77722782dc34af6(regime);
                    bencher.iter(|| reference_d77722782dc34af6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA3080D337305723.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca3080d337305723(regime);
                    bencher.iter(|| rust_ca3080d337305723(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA3080D337305723.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca3080d337305723(regime);
                    bencher.iter(|| reference_ca3080d337305723(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5AC246FC48F76752.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ac246fc48f76752(regime);
                    bencher.iter(|| native_5ac246fc48f76752(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AC246FC48F76752.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ac246fc48f76752(regime);
                    bencher.iter(|| rust_5ac246fc48f76752(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AC246FC48F76752.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ac246fc48f76752(regime);
                    bencher.iter(|| reference_5ac246fc48f76752(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_547D712425839023.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_547d712425839023(regime);
                    bencher.iter(|| rust_547d712425839023(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_547D712425839023.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_547d712425839023(regime);
                    bencher.iter(|| reference_547d712425839023(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_601113889F09F310.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_601113889f09f310(regime);
                    bencher.iter(|| native_601113889f09f310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_601113889F09F310.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_601113889f09f310(regime);
                    bencher.iter(|| rust_601113889f09f310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_601113889F09F310.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_601113889f09f310(regime);
                    bencher.iter(|| reference_601113889f09f310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_00EECEBBFA97FC0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_00eecebbfa97fc0e(regime);
                    bencher.iter(|| native_00eecebbfa97fc0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00EECEBBFA97FC0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00eecebbfa97fc0e(regime);
                    bencher.iter(|| rust_00eecebbfa97fc0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00EECEBBFA97FC0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00eecebbfa97fc0e(regime);
                    bencher.iter(|| reference_00eecebbfa97fc0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A94DE0243B977F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a94de0243b977f0(regime);
                    bencher.iter(|| rust_3a94de0243b977f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A94DE0243B977F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a94de0243b977f0(regime);
                    bencher.iter(|| reference_3a94de0243b977f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7FA78D5E3E2C3B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7fa78d5e3e2c3b7(regime);
                    bencher.iter(|| native_a7fa78d5e3e2c3b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7FA78D5E3E2C3B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7fa78d5e3e2c3b7(regime);
                    bencher.iter(|| rust_a7fa78d5e3e2c3b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7FA78D5E3E2C3B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7fa78d5e3e2c3b7(regime);
                    bencher.iter(|| reference_a7fa78d5e3e2c3b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9AD1610C36775DAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9ad1610c36775dab(regime);
                    bencher.iter(|| native_9ad1610c36775dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AD1610C36775DAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ad1610c36775dab(regime);
                    bencher.iter(|| rust_9ad1610c36775dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AD1610C36775DAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ad1610c36775dab(regime);
                    bencher.iter(|| reference_9ad1610c36775dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8FBE3CDBE840AB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8fbe3cdbe840ab4(regime);
                    bencher.iter(|| rust_c8fbe3cdbe840ab4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8FBE3CDBE840AB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8fbe3cdbe840ab4(regime);
                    bencher.iter(|| reference_c8fbe3cdbe840ab4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98D9973B3B0E1AA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98d9973b3b0e1aa7(regime);
                    bencher.iter(|| rust_98d9973b3b0e1aa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98D9973B3B0E1AA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98d9973b3b0e1aa7(regime);
                    bencher.iter(|| reference_98d9973b3b0e1aa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D2193A95B4ECD153.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2193a95b4ecd153(regime);
                    bencher.iter(|| native_d2193a95b4ecd153(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2193A95B4ECD153.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2193a95b4ecd153(regime);
                    bencher.iter(|| rust_d2193a95b4ecd153(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2193A95B4ECD153.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2193a95b4ecd153(regime);
                    bencher.iter(|| reference_d2193a95b4ecd153(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44FC35DF28952F33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44fc35df28952f33(regime);
                    bencher.iter(|| native_44fc35df28952f33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44FC35DF28952F33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44fc35df28952f33(regime);
                    bencher.iter(|| rust_44fc35df28952f33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44FC35DF28952F33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44fc35df28952f33(regime);
                    bencher.iter(|| reference_44fc35df28952f33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C65EA170C2D29B70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c65ea170c2d29b70(regime);
                    bencher.iter(|| native_c65ea170c2d29b70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C65EA170C2D29B70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c65ea170c2d29b70(regime);
                    bencher.iter(|| rust_c65ea170c2d29b70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C65EA170C2D29B70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c65ea170c2d29b70(regime);
                    bencher.iter(|| reference_c65ea170c2d29b70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9DAC0E28510B8238.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9dac0e28510b8238(regime);
                    bencher.iter(|| native_9dac0e28510b8238(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DAC0E28510B8238.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9dac0e28510b8238(regime);
                    bencher.iter(|| rust_9dac0e28510b8238(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DAC0E28510B8238.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9dac0e28510b8238(regime);
                    bencher.iter(|| reference_9dac0e28510b8238(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1AFA83866745348A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1afa83866745348a(regime);
                    bencher.iter(|| native_1afa83866745348a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1AFA83866745348A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1afa83866745348a(regime);
                    bencher.iter(|| rust_1afa83866745348a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AFA83866745348A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1afa83866745348a(regime);
                    bencher.iter(|| reference_1afa83866745348a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7818C28DFBB5DD26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7818c28dfbb5dd26(regime);
                    bencher.iter(|| native_7818c28dfbb5dd26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7818C28DFBB5DD26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7818c28dfbb5dd26(regime);
                    bencher.iter(|| rust_7818c28dfbb5dd26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7818C28DFBB5DD26.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7818c28dfbb5dd26(regime);
                    bencher.iter(|| reference_7818c28dfbb5dd26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_824625D2384EA9A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_824625d2384ea9a0(regime);
                    bencher.iter(|| rust_824625d2384ea9a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_824625D2384EA9A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_824625d2384ea9a0(regime);
                    bencher.iter(|| reference_824625d2384ea9a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B49411C9227CD76D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b49411c9227cd76d(regime);
                    bencher.iter(|| rust_b49411c9227cd76d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B49411C9227CD76D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b49411c9227cd76d(regime);
                    bencher.iter(|| reference_b49411c9227cd76d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC3BA6EE98580B93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc3ba6ee98580b93(regime);
                    bencher.iter(|| rust_fc3ba6ee98580b93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC3BA6EE98580B93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc3ba6ee98580b93(regime);
                    bencher.iter(|| reference_fc3ba6ee98580b93(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_03DCDDFD0AFE8448 , REFERENCE_03DCDDFD0AFE8448 , NATIVE_0BD25ADD48E70625 , RUST_0BD25ADD48E70625 , REFERENCE_0BD25ADD48E70625 , NATIVE_6FB3B435996AF6D3 , RUST_6FB3B435996AF6D3 , REFERENCE_6FB3B435996AF6D3 , NATIVE_6C2E29DF21F12E94 , RUST_6C2E29DF21F12E94 , REFERENCE_6C2E29DF21F12E94 , NATIVE_5EB37F7D34A84310 , RUST_5EB37F7D34A84310 , REFERENCE_5EB37F7D34A84310 , NATIVE_194DC594A648F44B , RUST_194DC594A648F44B , REFERENCE_194DC594A648F44B , NATIVE_04D6BE2EBCA4679F , RUST_04D6BE2EBCA4679F , REFERENCE_04D6BE2EBCA4679F , NATIVE_D8F50135989131F3 , RUST_D8F50135989131F3 , REFERENCE_D8F50135989131F3 , NATIVE_B246F83DB26058C5 , RUST_B246F83DB26058C5 , REFERENCE_B246F83DB26058C5 , NATIVE_2D43CC7DF5FD9FCE , RUST_2D43CC7DF5FD9FCE , REFERENCE_2D43CC7DF5FD9FCE , NATIVE_FDA6117A215134B5 , RUST_FDA6117A215134B5 , REFERENCE_FDA6117A215134B5 , NATIVE_C7664BE9EEB71A29 , RUST_C7664BE9EEB71A29 , REFERENCE_C7664BE9EEB71A29 , NATIVE_D77722782DC34AF6 , RUST_D77722782DC34AF6 , REFERENCE_D77722782DC34AF6 , RUST_CA3080D337305723 , REFERENCE_CA3080D337305723 , NATIVE_5AC246FC48F76752 , RUST_5AC246FC48F76752 , REFERENCE_5AC246FC48F76752 , RUST_547D712425839023 , REFERENCE_547D712425839023 , NATIVE_601113889F09F310 , RUST_601113889F09F310 , REFERENCE_601113889F09F310 , NATIVE_00EECEBBFA97FC0E , RUST_00EECEBBFA97FC0E , REFERENCE_00EECEBBFA97FC0E , RUST_3A94DE0243B977F0 , REFERENCE_3A94DE0243B977F0 , NATIVE_A7FA78D5E3E2C3B7 , RUST_A7FA78D5E3E2C3B7 , REFERENCE_A7FA78D5E3E2C3B7 , NATIVE_9AD1610C36775DAB , RUST_9AD1610C36775DAB , REFERENCE_9AD1610C36775DAB , RUST_C8FBE3CDBE840AB4 , REFERENCE_C8FBE3CDBE840AB4 , RUST_98D9973B3B0E1AA7 , REFERENCE_98D9973B3B0E1AA7 , NATIVE_D2193A95B4ECD153 , RUST_D2193A95B4ECD153 , REFERENCE_D2193A95B4ECD153 , NATIVE_44FC35DF28952F33 , RUST_44FC35DF28952F33 , REFERENCE_44FC35DF28952F33 , NATIVE_C65EA170C2D29B70 , RUST_C65EA170C2D29B70 , REFERENCE_C65EA170C2D29B70 , NATIVE_9DAC0E28510B8238 , RUST_9DAC0E28510B8238 , REFERENCE_9DAC0E28510B8238 , NATIVE_1AFA83866745348A , RUST_1AFA83866745348A , REFERENCE_1AFA83866745348A , NATIVE_7818C28DFBB5DD26 , RUST_7818C28DFBB5DD26 , REFERENCE_7818C28DFBB5DD26 , RUST_824625D2384EA9A0 , REFERENCE_824625D2384EA9A0 , RUST_B49411C9227CD76D , REFERENCE_B49411C9227CD76D , RUST_FC3BA6EE98580B93 , REFERENCE_FC3BA6EE98580B93] , } , } ,);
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
