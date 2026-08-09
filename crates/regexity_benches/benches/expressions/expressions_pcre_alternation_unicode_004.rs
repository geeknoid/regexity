//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_004";
regexity::regex!(
    Native0,
    "(\\$|[\\S]+)=~\\[\\]\\;(\\$|[\\S]+)\\=\\{[\\_]{3}\\:[\\+]{2}(\\$|[\\S]+)\\,[\\$]{4}\\:\\(\\!\\[\\]\\+[\"]{2}\\)[\\S]+",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(\\$|[\\S]+)=~\\[\\]\\;(\\$|[\\S]+)\\=\\{[\\_]{3}\\:[\\+]{2}(\\$|[\\S]+)\\,[\\$]{4}\\:\\(\\!\\[\\]\\+[\"]{2}\\)[\\S]+",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(->|::)(\\n\\s*(if|list)\\s*\\()", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(->|::)(\\n\\s*(if|list)\\s*\\()", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(name=\"|href=\"#)(\\d)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(name=\"|href=\"#)(\\d)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(opera|opr)(\\s*|\\/)([0-9.]+)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(opera|opr)(\\s*|\\/)([0-9.]+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(Brew MP|BMP)[ /](\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(Brew MP|BMP)[ /](\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(/|C:\\\\).*(.yaml|.yml)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(/|C:\\\\).*(.yaml|.yml)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(Obigo|OBIGO)[^\\d]*(\\d+)(?:.(\\d+)|)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(Obigo|OBIGO)[^\\d]*(\\d+)(?:.(\\d+)|)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(newpass|confpass)\\s*=\\s*\\x60", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(newpass|confpass)\\s*=\\s*\\x60", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(PodCruncher|Downcast)[ /]?(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(PodCruncher|Downcast)[ /]?(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(error|warning) at line (\\d+)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(error|warning) at line (\\d+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(MAXTHON|Maxthon) (\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(MAXTHON|Maxthon) (\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(AvastSecureBrowser|Avast)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(AvastSecureBrowser|Avast)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(AlohaBrowser|ABB)/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(AlohaBrowser|ABB)/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(conkeror|Conkeror)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(conkeror|Conkeror)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(hpw|web)OS/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(hpw|web)OS/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(Chromium|Chrome)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(Chromium|Chrome)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(Explorer|Collector)/(\\d+) CFNetwork",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(Explorer|Collector)/(\\d+) CFNetwork",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(Zune|BeyondPod) (\\d+)(?:\\.(\\d+)|)[\\);]",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(Zune|BeyondPod) (\\d+)(?:\\.(\\d+)|)[\\);]",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(EdgiOS|EdgA)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(EdgiOS|EdgA)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(issues|pulls)/\\d+", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(issues|pulls)/\\d+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(Pre|Pixi)/\\d+\\.\\d+", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(Pre|Pixi)/\\d+\\.\\d+", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(podracer|jPodder) v ?(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(podracer|jPodder) v ?(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(To|From):\\s(%s\\s\\-\\s)?%s:%s\\n",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(To|From):\\s(%s\\s\\-\\s)?%s:%s\\n",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(http|https)://gitpitch.com/[a-zA-Z0-9\\-/]*",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(http|https)://gitpitch.com/[a-zA-Z0-9\\-/]*",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(iPhone|iPad|iPod)(\\d+,\\d+)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(iPhone|iPad|iPod)(\\d+,\\d+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(iPod|iPhone|iPad).{1,200}GSA/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|) Mobile",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(iPod|iPhone|iPad).{1,200}GSA/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|) Mobile",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(iPod|iPhone|iPad).{1,200}Version/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(iPod|iPhone|iPad).{1,200}Version/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(iPod|iPhone|iPad).{1,200}Version/(\\d+)\\.(\\d+)(?:\\.(\\d+)|).{1,200}[ +]Safari",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(iPod|iPhone|iPad).{1,200}Version/(\\d+)\\.(\\d+)(?:\\.(\\d+)|).{1,200}[ +]Safari",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(iPhone|iPad|iPod).{0,100}Mac OS X.{0,100}Version/(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(iPhone|iPad|iPod).{0,100}Mac OS X.{0,100}Version/(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(1|true|yes)\\s", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(1|true|yes)\\s", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(var|new|return)\\s[_\\$]+\\s?", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(var|new|return)\\s[_\\$]+\\s?", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(Namoroka|Shiretoko|Minefield)/(\\d+)\\.(\\d+)([ab]\\d+[a-z]*|)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(Namoroka|Shiretoko|Minefield)/(\\d+)\\.(\\d+)([ab]\\d+[a-z]*|)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2585usize,
        id: "126602502f25d2a6",
        pattern: "(\\$|[\\S]+)=~\\[\\]\\;(\\$|[\\S]+)\\=\\{[\\_]{3}\\:[\\+]{2}(\\$|[\\S]+)\\,[\\$]{4}\\:\\(\\!\\[\\]\\+[\"]{2}\\)[\\S]+",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/packers/JJencode.yar",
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
        index: 623usize,
        id: "f70594a4bb8213bc",
        pattern: "(->|::)(\\n\\s*(if|list)\\s*\\()",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/PhpVisitor/PartialParserVisitor.php",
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
        index: 3153usize,
        id: "1068ec756a91accc",
        pattern: "(name=\"|href=\"#)(\\d)",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/util/fix-pod2html.pl",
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
        index: 3161usize,
        id: "62ed6e7bebf4421b",
        pattern: "(opera|opr)(\\s*|\\/)([0-9.]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_browser.php",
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
        index: 1855usize,
        id: "101049bdb21ee73b",
        pattern: "(Brew MP|BMP)[ /](\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 745usize,
        id: "5015ebf11b37c3be",
        pattern: "(/|C:\\\\).*(.yaml|.yml)",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/resource/inspec_waiver_file_entry.rb",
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
        index: 2066usize,
        id: "febd3fb7d476f452",
        pattern: "(Obigo|OBIGO)[^\\d]*(\\d+)(?:.(\\d+)|)",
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
        index: 3155usize,
        id: "42f19b76ab6354c7",
        pattern: "(newpass|confpass)\\s*=\\s*\\x60",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/raisecom_gpon_rce/raisecom_gpon_rce.rules",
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
        index: 2102usize,
        id: "1399d235a5750724",
        pattern: "(PodCruncher|Downcast)[ /]?(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 3044usize,
        id: "a73d020124cb21b7",
        pattern: "(error|warning) at line (\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Generic/Sniffs/Debug/CSSLintSniff.php",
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
        index: 2018usize,
        id: "1011581aa7ce26da",
        pattern: "(MAXTHON|Maxthon) (\\d+)\\.(\\d+)",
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
        index: 1840usize,
        id: "4671ed410a251bc2",
        pattern: "(AvastSecureBrowser|Avast)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1816usize,
        id: "b925bf26f7be9987",
        pattern: "(AlohaBrowser|ABB)/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 3027usize,
        id: "277f6d1fcdf16c7b",
        pattern: "(conkeror|Conkeror)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 3072usize,
        id: "825f2f0f0fe14cc4",
        pattern: "(hpw|web)OS/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 1893usize,
        id: "e3c2b801dcf7fce9",
        pattern: "(Chromium|Chrome)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 1935usize,
        id: "238a9917eebb4b4c",
        pattern: "(Explorer|Collector)/(\\d+) CFNetwork",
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
        index: 2270usize,
        id: "af04608a7b991c54",
        pattern: "(Zune|BeyondPod) (\\d+)(?:\\.(\\d+)|)[\\);]",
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
        index: 1928usize,
        id: "93814b9aee521c79",
        pattern: "(EdgiOS|EdgA)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 3112usize,
        id: "1eb25d4d2a682d98",
        pattern: "(issues|pulls)/\\d+",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/github_tag/github_issue_tag.rb",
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
        index: 2106usize,
        id: "addb1cc769b72ef0",
        pattern: "(Pre|Pixi)/\\d+\\.\\d+",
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
        index: 3170usize,
        id: "50ebc0b66ae0f021",
        pattern: "(podracer|jPodder) v ?(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 2195usize,
        id: "cf9631012ac722b5",
        pattern: "(To|From):\\s(%s\\s\\-\\s)?%s:%s\\n",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_triton_mal_sshdoor.yar",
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
        index: 3080usize,
        id: "d3ba939d5b7e6005",
        pattern: "(http|https)://gitpitch.com/[a-zA-Z0-9\\-/]*",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/git_pitch_tag.rb",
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
        index: 3085usize,
        id: "4c700da5d5141e56",
        pattern: "(iPhone|iPad|iPod)(\\d+,\\d+)",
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
        index: 3090usize,
        id: "4e405b49c90dd03c",
        pattern: "(iPod|iPhone|iPad).{1,200}GSA/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|) Mobile",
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
        index: 3091usize,
        id: "a8c1dc585357362f",
        pattern: "(iPod|iPhone|iPad).{1,200}Version/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 3092usize,
        id: "384e281aa01f7257",
        pattern: "(iPod|iPhone|iPad).{1,200}Version/(\\d+)\\.(\\d+)(?:\\.(\\d+)|).{1,200}[ +]Safari",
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
        index: 3086usize,
        id: "8548437e3a944fc7",
        pattern: "(iPhone|iPad|iPod).{0,100}Mac OS X.{0,100}Version/(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 755usize,
        id: "4b2fd8932a5a4025",
        pattern: "(1|true|yes)\\s",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsserver.perl",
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
        index: 3232usize,
        id: "d08f82847146acf6",
        pattern: "(var|new|return)\\s[_\\$]+\\s?",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_TradeSecret.yar",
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
        index: 2040usize,
        id: "b3a1f508377be89b",
        pattern: "(Namoroka|Shiretoko|Minefield)/(\\d+)\\.(\\d+)([ab]\\d+[a-z]*|)",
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
    fn setup_native_126602502f25d2a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_126602502F25D2A6,
        GROUP_NAME,
        "count_pcre_s_s_3_2_126602502f25d2a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_126602502f25d2a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_126602502f25d2a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_126602502f25d2a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_126602502f25d2a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_126602502f25d2a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_126602502f25d2a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_126602502f25d2a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_126602502f25d2a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_126602502f25d2a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_126602502f25d2a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_126602502f25d2a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_126602502f25d2a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_126602502f25d2a6)]
    fn native_126602502f25d2a6(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_126602502f25d2a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_126602502f25d2a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_126602502F25D2A6,
        GROUP_NAME,
        "count_rust_s_s_3_2_126602502f25d2a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_126602502f25d2a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_126602502f25d2a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_126602502f25d2a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_126602502f25d2a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_126602502f25d2a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_126602502f25d2a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_126602502f25d2a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_126602502f25d2a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_126602502f25d2a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_126602502f25d2a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_126602502f25d2a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_126602502f25d2a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_126602502f25d2a6)]
    fn rust_126602502f25d2a6(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_126602502f25d2a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_126602502f25d2a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_126602502F25D2A6,
        GROUP_NAME,
        "count_rust_s_s_3_2_126602502f25d2a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_126602502f25d2a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_126602502f25d2a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_126602502f25d2a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_126602502f25d2a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_126602502f25d2a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_126602502f25d2a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_126602502f25d2a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_126602502f25d2a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_126602502f25d2a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_126602502f25d2a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_126602502f25d2a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_126602502f25d2a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_126602502f25d2a6)]
    fn reference_126602502f25d2a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_126602502f25d2a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f70594a4bb8213bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F70594A4BB8213BC,
        GROUP_NAME,
        "count_pcre_n_s_if_list_f70594a4bb8213bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f70594a4bb8213bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f70594a4bb8213bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f70594a4bb8213bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f70594a4bb8213bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f70594a4bb8213bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f70594a4bb8213bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f70594a4bb8213bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f70594a4bb8213bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_f70594a4bb8213bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f70594a4bb8213bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_f70594a4bb8213bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f70594a4bb8213bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f70594a4bb8213bc)]
    fn native_f70594a4bb8213bc(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f70594a4bb8213bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f70594a4bb8213bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F70594A4BB8213BC,
        GROUP_NAME,
        "count_rust_n_s_if_list_f70594a4bb8213bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f70594a4bb8213bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f70594a4bb8213bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f70594a4bb8213bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f70594a4bb8213bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f70594a4bb8213bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f70594a4bb8213bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f70594a4bb8213bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f70594a4bb8213bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f70594a4bb8213bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f70594a4bb8213bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f70594a4bb8213bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f70594a4bb8213bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f70594a4bb8213bc)]
    fn rust_f70594a4bb8213bc(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f70594a4bb8213bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f70594a4bb8213bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F70594A4BB8213BC,
        GROUP_NAME,
        "count_rust_n_s_if_list_f70594a4bb8213bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f70594a4bb8213bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f70594a4bb8213bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f70594a4bb8213bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f70594a4bb8213bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f70594a4bb8213bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f70594a4bb8213bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f70594a4bb8213bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f70594a4bb8213bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f70594a4bb8213bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f70594a4bb8213bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f70594a4bb8213bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f70594a4bb8213bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f70594a4bb8213bc)]
    fn reference_f70594a4bb8213bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f70594a4bb8213bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1068ec756a91accc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1068EC756A91ACCC,
        GROUP_NAME,
        "count_pcre_name_href_d_1068ec756a91accc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1068ec756a91accc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1068ec756a91accc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1068ec756a91accc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1068ec756a91accc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1068ec756a91accc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1068ec756a91accc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1068ec756a91accc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1068ec756a91accc)]
    #[bench::space_run(args = (8usize), setup = setup_native_1068ec756a91accc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1068ec756a91accc)]
    #[bench::alternating(args = (10usize), setup = setup_native_1068ec756a91accc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1068ec756a91accc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1068ec756a91accc)]
    fn native_1068ec756a91accc(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1068ec756a91accc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1068ec756a91accc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1068EC756A91ACCC,
        GROUP_NAME,
        "count_rust_name_href_d_1068ec756a91accc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1068ec756a91accc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1068ec756a91accc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1068ec756a91accc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1068ec756a91accc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1068ec756a91accc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1068ec756a91accc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1068ec756a91accc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1068ec756a91accc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1068ec756a91accc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1068ec756a91accc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1068ec756a91accc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1068ec756a91accc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1068ec756a91accc)]
    fn rust_1068ec756a91accc(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1068ec756a91accc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1068ec756a91accc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1068EC756A91ACCC,
        GROUP_NAME,
        "count_rust_name_href_d_1068ec756a91accc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1068ec756a91accc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1068ec756a91accc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1068ec756a91accc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1068ec756a91accc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1068ec756a91accc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1068ec756a91accc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1068ec756a91accc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1068ec756a91accc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1068ec756a91accc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1068ec756a91accc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1068ec756a91accc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1068ec756a91accc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1068ec756a91accc)]
    fn reference_1068ec756a91accc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1068ec756a91accc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62ed6e7bebf4421b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62ED6E7BEBF4421B,
        GROUP_NAME,
        "count_rust_opera_opr_s_0_62ed6e7bebf4421b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62ed6e7bebf4421b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62ed6e7bebf4421b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62ed6e7bebf4421b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62ed6e7bebf4421b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62ed6e7bebf4421b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62ed6e7bebf4421b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62ed6e7bebf4421b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62ed6e7bebf4421b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62ed6e7bebf4421b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62ed6e7bebf4421b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62ed6e7bebf4421b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62ed6e7bebf4421b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62ed6e7bebf4421b)]
    fn rust_62ed6e7bebf4421b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62ed6e7bebf4421b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62ed6e7bebf4421b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62ED6E7BEBF4421B,
        GROUP_NAME,
        "count_rust_opera_opr_s_0_62ed6e7bebf4421b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62ed6e7bebf4421b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62ed6e7bebf4421b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62ed6e7bebf4421b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62ed6e7bebf4421b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62ed6e7bebf4421b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62ed6e7bebf4421b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62ed6e7bebf4421b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62ed6e7bebf4421b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62ed6e7bebf4421b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62ed6e7bebf4421b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62ed6e7bebf4421b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62ed6e7bebf4421b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62ed6e7bebf4421b)]
    fn reference_62ed6e7bebf4421b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62ed6e7bebf4421b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_101049bdb21ee73b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_101049BDB21EE73B,
        GROUP_NAME,
        "count_pcre_brew_mp_bmp_d_101049bdb21ee73b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_101049bdb21ee73b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_101049bdb21ee73b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_101049bdb21ee73b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_101049bdb21ee73b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_101049bdb21ee73b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_101049bdb21ee73b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_101049bdb21ee73b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_101049bdb21ee73b)]
    #[bench::space_run(args = (8usize), setup = setup_native_101049bdb21ee73b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_101049bdb21ee73b)]
    #[bench::alternating(args = (10usize), setup = setup_native_101049bdb21ee73b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_101049bdb21ee73b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_101049bdb21ee73b)]
    fn native_101049bdb21ee73b(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_101049bdb21ee73b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_101049bdb21ee73b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_101049BDB21EE73B,
        GROUP_NAME,
        "count_rust_brew_mp_bmp_d_101049bdb21ee73b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_101049bdb21ee73b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_101049bdb21ee73b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_101049bdb21ee73b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_101049bdb21ee73b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_101049bdb21ee73b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_101049bdb21ee73b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_101049bdb21ee73b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_101049bdb21ee73b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_101049bdb21ee73b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_101049bdb21ee73b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_101049bdb21ee73b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_101049bdb21ee73b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_101049bdb21ee73b)]
    fn rust_101049bdb21ee73b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_101049bdb21ee73b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_101049bdb21ee73b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_101049BDB21EE73B,
        GROUP_NAME,
        "count_rust_brew_mp_bmp_d_101049bdb21ee73b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_101049bdb21ee73b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_101049bdb21ee73b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_101049bdb21ee73b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_101049bdb21ee73b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_101049bdb21ee73b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_101049bdb21ee73b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_101049bdb21ee73b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_101049bdb21ee73b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_101049bdb21ee73b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_101049bdb21ee73b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_101049bdb21ee73b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_101049bdb21ee73b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_101049bdb21ee73b)]
    fn reference_101049bdb21ee73b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_101049bdb21ee73b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5015ebf11b37c3be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5015EBF11B37C3BE,
        GROUP_NAME,
        "count_rust_c_yaml_yml_5015ebf11b37c3be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5015ebf11b37c3be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5015ebf11b37c3be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5015ebf11b37c3be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5015ebf11b37c3be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5015ebf11b37c3be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5015ebf11b37c3be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5015ebf11b37c3be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5015ebf11b37c3be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5015ebf11b37c3be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5015ebf11b37c3be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5015ebf11b37c3be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5015ebf11b37c3be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5015ebf11b37c3be)]
    fn rust_5015ebf11b37c3be(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5015ebf11b37c3be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5015ebf11b37c3be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5015EBF11B37C3BE,
        GROUP_NAME,
        "count_rust_c_yaml_yml_5015ebf11b37c3be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5015ebf11b37c3be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5015ebf11b37c3be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5015ebf11b37c3be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5015ebf11b37c3be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5015ebf11b37c3be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5015ebf11b37c3be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5015ebf11b37c3be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5015ebf11b37c3be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5015ebf11b37c3be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5015ebf11b37c3be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5015ebf11b37c3be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5015ebf11b37c3be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5015ebf11b37c3be)]
    fn reference_5015ebf11b37c3be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5015ebf11b37c3be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_febd3fb7d476f452(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FEBD3FB7D476F452,
        GROUP_NAME,
        "count_pcre_obigo_obigo_d_d_febd3fb7d476f452"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_febd3fb7d476f452)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_febd3fb7d476f452)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_febd3fb7d476f452)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_febd3fb7d476f452)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_febd3fb7d476f452)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_febd3fb7d476f452)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_febd3fb7d476f452)]
    #[bench::zero_run(args = (7usize), setup = setup_native_febd3fb7d476f452)]
    #[bench::space_run(args = (8usize), setup = setup_native_febd3fb7d476f452)]
    #[bench::newline_run(args = (9usize), setup = setup_native_febd3fb7d476f452)]
    #[bench::alternating(args = (10usize), setup = setup_native_febd3fb7d476f452)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_febd3fb7d476f452)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_febd3fb7d476f452)]
    fn native_febd3fb7d476f452(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_febd3fb7d476f452"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_febd3fb7d476f452(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FEBD3FB7D476F452,
        GROUP_NAME,
        "count_rust_obigo_obigo_d_d_febd3fb7d476f452"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_febd3fb7d476f452)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_febd3fb7d476f452)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_febd3fb7d476f452)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_febd3fb7d476f452)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_febd3fb7d476f452)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_febd3fb7d476f452)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_febd3fb7d476f452)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_febd3fb7d476f452)]
    #[bench::space_run(args = (8usize), setup = setup_rust_febd3fb7d476f452)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_febd3fb7d476f452)]
    #[bench::alternating(args = (10usize), setup = setup_rust_febd3fb7d476f452)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_febd3fb7d476f452)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_febd3fb7d476f452)]
    fn rust_febd3fb7d476f452(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_febd3fb7d476f452"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_febd3fb7d476f452(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEBD3FB7D476F452,
        GROUP_NAME,
        "count_rust_obigo_obigo_d_d_febd3fb7d476f452"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_febd3fb7d476f452)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_febd3fb7d476f452)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_febd3fb7d476f452)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_febd3fb7d476f452)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_febd3fb7d476f452)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_febd3fb7d476f452)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_febd3fb7d476f452)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_febd3fb7d476f452)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_febd3fb7d476f452)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_febd3fb7d476f452)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_febd3fb7d476f452)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_febd3fb7d476f452)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_febd3fb7d476f452)]
    fn reference_febd3fb7d476f452(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_febd3fb7d476f452"
        );
        std::hint::black_box(result)
    }
    fn setup_native_42f19b76ab6354c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_42F19B76AB6354C7,
        GROUP_NAME,
        "count_pcre_newpass_confpass_s_s_42f19b76ab6354c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_42f19b76ab6354c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42f19b76ab6354c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42f19b76ab6354c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42f19b76ab6354c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42f19b76ab6354c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42f19b76ab6354c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42f19b76ab6354c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42f19b76ab6354c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_42f19b76ab6354c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42f19b76ab6354c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_42f19b76ab6354c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42f19b76ab6354c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42f19b76ab6354c7)]
    fn native_42f19b76ab6354c7(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42f19b76ab6354c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42f19b76ab6354c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42F19B76AB6354C7,
        GROUP_NAME,
        "count_rust_newpass_confpass_s_s_42f19b76ab6354c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42f19b76ab6354c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42f19b76ab6354c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42f19b76ab6354c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42f19b76ab6354c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42f19b76ab6354c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42f19b76ab6354c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42f19b76ab6354c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42f19b76ab6354c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42f19b76ab6354c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42f19b76ab6354c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42f19b76ab6354c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42f19b76ab6354c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42f19b76ab6354c7)]
    fn rust_42f19b76ab6354c7(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42f19b76ab6354c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42f19b76ab6354c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42F19B76AB6354C7,
        GROUP_NAME,
        "count_rust_newpass_confpass_s_s_42f19b76ab6354c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42f19b76ab6354c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42f19b76ab6354c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42f19b76ab6354c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42f19b76ab6354c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42f19b76ab6354c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42f19b76ab6354c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42f19b76ab6354c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42f19b76ab6354c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42f19b76ab6354c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42f19b76ab6354c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42f19b76ab6354c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42f19b76ab6354c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42f19b76ab6354c7)]
    fn reference_42f19b76ab6354c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42f19b76ab6354c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1399d235a5750724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1399D235A5750724,
        GROUP_NAME,
        "count_pcre_podcruncher_downcast_d_d_1399d235a5750724"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1399d235a5750724)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1399d235a5750724)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1399d235a5750724)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1399d235a5750724)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1399d235a5750724)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1399d235a5750724)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1399d235a5750724)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1399d235a5750724)]
    #[bench::space_run(args = (8usize), setup = setup_native_1399d235a5750724)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1399d235a5750724)]
    #[bench::alternating(args = (10usize), setup = setup_native_1399d235a5750724)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1399d235a5750724)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1399d235a5750724)]
    fn native_1399d235a5750724(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1399d235a5750724"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1399d235a5750724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1399D235A5750724,
        GROUP_NAME,
        "count_rust_podcruncher_downcast_d_d_1399d235a5750724"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1399d235a5750724)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1399d235a5750724)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1399d235a5750724)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1399d235a5750724)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1399d235a5750724)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1399d235a5750724)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1399d235a5750724)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1399d235a5750724)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1399d235a5750724)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1399d235a5750724)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1399d235a5750724)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1399d235a5750724)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1399d235a5750724)]
    fn rust_1399d235a5750724(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1399d235a5750724"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1399d235a5750724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1399D235A5750724,
        GROUP_NAME,
        "count_rust_podcruncher_downcast_d_d_1399d235a5750724"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1399d235a5750724)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1399d235a5750724)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1399d235a5750724)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1399d235a5750724)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1399d235a5750724)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1399d235a5750724)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1399d235a5750724)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1399d235a5750724)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1399d235a5750724)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1399d235a5750724)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1399d235a5750724)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1399d235a5750724)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1399d235a5750724)]
    fn reference_1399d235a5750724(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1399d235a5750724"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a73d020124cb21b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A73D020124CB21B7,
        GROUP_NAME,
        "count_pcre_error_warning_at_line_a73d020124cb21b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a73d020124cb21b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a73d020124cb21b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a73d020124cb21b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a73d020124cb21b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a73d020124cb21b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a73d020124cb21b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a73d020124cb21b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a73d020124cb21b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_a73d020124cb21b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a73d020124cb21b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_a73d020124cb21b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a73d020124cb21b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a73d020124cb21b7)]
    fn native_a73d020124cb21b7(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a73d020124cb21b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a73d020124cb21b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A73D020124CB21B7,
        GROUP_NAME,
        "count_rust_error_warning_at_line_a73d020124cb21b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a73d020124cb21b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a73d020124cb21b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a73d020124cb21b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a73d020124cb21b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a73d020124cb21b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a73d020124cb21b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a73d020124cb21b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a73d020124cb21b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a73d020124cb21b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a73d020124cb21b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a73d020124cb21b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a73d020124cb21b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a73d020124cb21b7)]
    fn rust_a73d020124cb21b7(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a73d020124cb21b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a73d020124cb21b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A73D020124CB21B7,
        GROUP_NAME,
        "count_rust_error_warning_at_line_a73d020124cb21b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a73d020124cb21b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a73d020124cb21b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a73d020124cb21b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a73d020124cb21b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a73d020124cb21b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a73d020124cb21b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a73d020124cb21b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a73d020124cb21b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a73d020124cb21b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a73d020124cb21b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a73d020124cb21b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a73d020124cb21b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a73d020124cb21b7)]
    fn reference_a73d020124cb21b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a73d020124cb21b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1011581aa7ce26da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1011581AA7CE26DA,
        GROUP_NAME,
        "count_pcre_maxthon_maxthon_d_d_1011581aa7ce26da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1011581aa7ce26da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1011581aa7ce26da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1011581aa7ce26da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1011581aa7ce26da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1011581aa7ce26da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1011581aa7ce26da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1011581aa7ce26da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1011581aa7ce26da)]
    #[bench::space_run(args = (8usize), setup = setup_native_1011581aa7ce26da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1011581aa7ce26da)]
    #[bench::alternating(args = (10usize), setup = setup_native_1011581aa7ce26da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1011581aa7ce26da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1011581aa7ce26da)]
    fn native_1011581aa7ce26da(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1011581aa7ce26da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1011581aa7ce26da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1011581AA7CE26DA,
        GROUP_NAME,
        "count_rust_maxthon_maxthon_d_d_1011581aa7ce26da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1011581aa7ce26da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1011581aa7ce26da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1011581aa7ce26da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1011581aa7ce26da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1011581aa7ce26da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1011581aa7ce26da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1011581aa7ce26da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1011581aa7ce26da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1011581aa7ce26da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1011581aa7ce26da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1011581aa7ce26da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1011581aa7ce26da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1011581aa7ce26da)]
    fn rust_1011581aa7ce26da(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1011581aa7ce26da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1011581aa7ce26da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1011581AA7CE26DA,
        GROUP_NAME,
        "count_rust_maxthon_maxthon_d_d_1011581aa7ce26da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1011581aa7ce26da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1011581aa7ce26da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1011581aa7ce26da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1011581aa7ce26da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1011581aa7ce26da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1011581aa7ce26da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1011581aa7ce26da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1011581aa7ce26da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1011581aa7ce26da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1011581aa7ce26da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1011581aa7ce26da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1011581aa7ce26da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1011581aa7ce26da)]
    fn reference_1011581aa7ce26da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1011581aa7ce26da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4671ed410a251bc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4671ED410A251BC2,
        GROUP_NAME,
        "count_pcre_avastsecurebrowser_avast_d_d_4671ed410a251bc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4671ed410a251bc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4671ed410a251bc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4671ed410a251bc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4671ed410a251bc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4671ed410a251bc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4671ed410a251bc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4671ed410a251bc2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4671ed410a251bc2)]
    #[bench::space_run(args = (8usize), setup = setup_native_4671ed410a251bc2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4671ed410a251bc2)]
    #[bench::alternating(args = (10usize), setup = setup_native_4671ed410a251bc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4671ed410a251bc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4671ed410a251bc2)]
    fn native_4671ed410a251bc2(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4671ed410a251bc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4671ed410a251bc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4671ED410A251BC2,
        GROUP_NAME,
        "count_rust_avastsecurebrowser_avast_d_d_4671ed410a251bc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4671ed410a251bc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4671ed410a251bc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4671ed410a251bc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4671ed410a251bc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4671ed410a251bc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4671ed410a251bc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4671ed410a251bc2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4671ed410a251bc2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4671ed410a251bc2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4671ed410a251bc2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4671ed410a251bc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4671ed410a251bc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4671ed410a251bc2)]
    fn rust_4671ed410a251bc2(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4671ed410a251bc2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4671ed410a251bc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4671ED410A251BC2,
        GROUP_NAME,
        "count_rust_avastsecurebrowser_avast_d_d_4671ed410a251bc2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4671ed410a251bc2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4671ed410a251bc2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4671ed410a251bc2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4671ed410a251bc2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4671ed410a251bc2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4671ed410a251bc2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4671ed410a251bc2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4671ed410a251bc2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4671ed410a251bc2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4671ed410a251bc2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4671ed410a251bc2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4671ed410a251bc2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4671ed410a251bc2)]
    fn reference_4671ed410a251bc2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4671ed410a251bc2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b925bf26f7be9987(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B925BF26F7BE9987,
        GROUP_NAME,
        "count_pcre_alohabrowser_abb_d_d_b925bf26f7be9987"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b925bf26f7be9987)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b925bf26f7be9987)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b925bf26f7be9987)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b925bf26f7be9987)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b925bf26f7be9987)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b925bf26f7be9987)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b925bf26f7be9987)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b925bf26f7be9987)]
    #[bench::space_run(args = (8usize), setup = setup_native_b925bf26f7be9987)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b925bf26f7be9987)]
    #[bench::alternating(args = (10usize), setup = setup_native_b925bf26f7be9987)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b925bf26f7be9987)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b925bf26f7be9987)]
    fn native_b925bf26f7be9987(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b925bf26f7be9987"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b925bf26f7be9987(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B925BF26F7BE9987,
        GROUP_NAME,
        "count_rust_alohabrowser_abb_d_d_b925bf26f7be9987"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b925bf26f7be9987)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b925bf26f7be9987)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b925bf26f7be9987)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b925bf26f7be9987)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b925bf26f7be9987)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b925bf26f7be9987)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b925bf26f7be9987)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b925bf26f7be9987)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b925bf26f7be9987)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b925bf26f7be9987)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b925bf26f7be9987)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b925bf26f7be9987)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b925bf26f7be9987)]
    fn rust_b925bf26f7be9987(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b925bf26f7be9987"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b925bf26f7be9987(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B925BF26F7BE9987,
        GROUP_NAME,
        "count_rust_alohabrowser_abb_d_d_b925bf26f7be9987"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b925bf26f7be9987)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b925bf26f7be9987)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b925bf26f7be9987)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b925bf26f7be9987)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b925bf26f7be9987)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b925bf26f7be9987)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b925bf26f7be9987)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b925bf26f7be9987)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b925bf26f7be9987)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b925bf26f7be9987)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b925bf26f7be9987)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b925bf26f7be9987)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b925bf26f7be9987)]
    fn reference_b925bf26f7be9987(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b925bf26f7be9987"
        );
        std::hint::black_box(result)
    }
    fn setup_native_277f6d1fcdf16c7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_277F6D1FCDF16C7B,
        GROUP_NAME,
        "count_pcre_conkeror_conkeror_d_d_277f6d1fcdf16c7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_277f6d1fcdf16c7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_277f6d1fcdf16c7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_277f6d1fcdf16c7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_277f6d1fcdf16c7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_277f6d1fcdf16c7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_277f6d1fcdf16c7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_277f6d1fcdf16c7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_277f6d1fcdf16c7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_277f6d1fcdf16c7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_277f6d1fcdf16c7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_277f6d1fcdf16c7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_277f6d1fcdf16c7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_277f6d1fcdf16c7b)]
    fn native_277f6d1fcdf16c7b(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_277f6d1fcdf16c7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_277f6d1fcdf16c7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_277F6D1FCDF16C7B,
        GROUP_NAME,
        "count_rust_conkeror_conkeror_d_d_277f6d1fcdf16c7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_277f6d1fcdf16c7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_277f6d1fcdf16c7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_277f6d1fcdf16c7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_277f6d1fcdf16c7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_277f6d1fcdf16c7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_277f6d1fcdf16c7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_277f6d1fcdf16c7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_277f6d1fcdf16c7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_277f6d1fcdf16c7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_277f6d1fcdf16c7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_277f6d1fcdf16c7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_277f6d1fcdf16c7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_277f6d1fcdf16c7b)]
    fn rust_277f6d1fcdf16c7b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_277f6d1fcdf16c7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_277f6d1fcdf16c7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_277F6D1FCDF16C7B,
        GROUP_NAME,
        "count_rust_conkeror_conkeror_d_d_277f6d1fcdf16c7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_277f6d1fcdf16c7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_277f6d1fcdf16c7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_277f6d1fcdf16c7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_277f6d1fcdf16c7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_277f6d1fcdf16c7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_277f6d1fcdf16c7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_277f6d1fcdf16c7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_277f6d1fcdf16c7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_277f6d1fcdf16c7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_277f6d1fcdf16c7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_277f6d1fcdf16c7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_277f6d1fcdf16c7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_277f6d1fcdf16c7b)]
    fn reference_277f6d1fcdf16c7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_277f6d1fcdf16c7b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_825f2f0f0fe14cc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_825F2F0F0FE14CC4,
        GROUP_NAME,
        "count_pcre_hpw_web_os_d_825f2f0f0fe14cc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_825f2f0f0fe14cc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_825f2f0f0fe14cc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_825f2f0f0fe14cc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_825f2f0f0fe14cc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_825f2f0f0fe14cc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_825f2f0f0fe14cc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_825f2f0f0fe14cc4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_825f2f0f0fe14cc4)]
    #[bench::space_run(args = (8usize), setup = setup_native_825f2f0f0fe14cc4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_825f2f0f0fe14cc4)]
    #[bench::alternating(args = (10usize), setup = setup_native_825f2f0f0fe14cc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_825f2f0f0fe14cc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_825f2f0f0fe14cc4)]
    fn native_825f2f0f0fe14cc4(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_825f2f0f0fe14cc4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_825f2f0f0fe14cc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_825F2F0F0FE14CC4,
        GROUP_NAME,
        "count_rust_hpw_web_os_d_825f2f0f0fe14cc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_825f2f0f0fe14cc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_825f2f0f0fe14cc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_825f2f0f0fe14cc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_825f2f0f0fe14cc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_825f2f0f0fe14cc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_825f2f0f0fe14cc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_825f2f0f0fe14cc4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_825f2f0f0fe14cc4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_825f2f0f0fe14cc4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_825f2f0f0fe14cc4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_825f2f0f0fe14cc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_825f2f0f0fe14cc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_825f2f0f0fe14cc4)]
    fn rust_825f2f0f0fe14cc4(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_825f2f0f0fe14cc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_825f2f0f0fe14cc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_825F2F0F0FE14CC4,
        GROUP_NAME,
        "count_rust_hpw_web_os_d_825f2f0f0fe14cc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_825f2f0f0fe14cc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_825f2f0f0fe14cc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_825f2f0f0fe14cc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_825f2f0f0fe14cc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_825f2f0f0fe14cc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_825f2f0f0fe14cc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_825f2f0f0fe14cc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_825f2f0f0fe14cc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_825f2f0f0fe14cc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_825f2f0f0fe14cc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_825f2f0f0fe14cc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_825f2f0f0fe14cc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_825f2f0f0fe14cc4)]
    fn reference_825f2f0f0fe14cc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_825f2f0f0fe14cc4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3c2b801dcf7fce9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3C2B801DCF7FCE9,
        GROUP_NAME,
        "count_pcre_chromium_chrome_d_d_e3c2b801dcf7fce9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3c2b801dcf7fce9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3c2b801dcf7fce9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3c2b801dcf7fce9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3c2b801dcf7fce9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3c2b801dcf7fce9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3c2b801dcf7fce9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3c2b801dcf7fce9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3c2b801dcf7fce9)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3c2b801dcf7fce9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3c2b801dcf7fce9)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3c2b801dcf7fce9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3c2b801dcf7fce9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3c2b801dcf7fce9)]
    fn native_e3c2b801dcf7fce9(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3c2b801dcf7fce9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3c2b801dcf7fce9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3C2B801DCF7FCE9,
        GROUP_NAME,
        "count_rust_chromium_chrome_d_d_e3c2b801dcf7fce9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3c2b801dcf7fce9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3c2b801dcf7fce9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3c2b801dcf7fce9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3c2b801dcf7fce9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3c2b801dcf7fce9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3c2b801dcf7fce9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3c2b801dcf7fce9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3c2b801dcf7fce9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3c2b801dcf7fce9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3c2b801dcf7fce9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3c2b801dcf7fce9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3c2b801dcf7fce9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3c2b801dcf7fce9)]
    fn rust_e3c2b801dcf7fce9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3c2b801dcf7fce9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3c2b801dcf7fce9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3C2B801DCF7FCE9,
        GROUP_NAME,
        "count_rust_chromium_chrome_d_d_e3c2b801dcf7fce9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3c2b801dcf7fce9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3c2b801dcf7fce9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3c2b801dcf7fce9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3c2b801dcf7fce9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3c2b801dcf7fce9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3c2b801dcf7fce9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3c2b801dcf7fce9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3c2b801dcf7fce9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3c2b801dcf7fce9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3c2b801dcf7fce9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3c2b801dcf7fce9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3c2b801dcf7fce9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3c2b801dcf7fce9)]
    fn reference_e3c2b801dcf7fce9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3c2b801dcf7fce9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_238a9917eebb4b4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_238A9917EEBB4B4C,
        GROUP_NAME,
        "count_pcre_explorer_collector_d_cfnetwo_238a9917eebb4b4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_238a9917eebb4b4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_238a9917eebb4b4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_238a9917eebb4b4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_238a9917eebb4b4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_238a9917eebb4b4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_238a9917eebb4b4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_238a9917eebb4b4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_238a9917eebb4b4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_238a9917eebb4b4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_238a9917eebb4b4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_238a9917eebb4b4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_238a9917eebb4b4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_238a9917eebb4b4c)]
    fn native_238a9917eebb4b4c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_238a9917eebb4b4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_238a9917eebb4b4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_238A9917EEBB4B4C,
        GROUP_NAME,
        "count_rust_explorer_collector_d_cfnetwo_238a9917eebb4b4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_238a9917eebb4b4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_238a9917eebb4b4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_238a9917eebb4b4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_238a9917eebb4b4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_238a9917eebb4b4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_238a9917eebb4b4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_238a9917eebb4b4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_238a9917eebb4b4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_238a9917eebb4b4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_238a9917eebb4b4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_238a9917eebb4b4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_238a9917eebb4b4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_238a9917eebb4b4c)]
    fn rust_238a9917eebb4b4c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_238a9917eebb4b4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_238a9917eebb4b4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_238A9917EEBB4B4C,
        GROUP_NAME,
        "count_rust_explorer_collector_d_cfnetwo_238a9917eebb4b4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_238a9917eebb4b4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_238a9917eebb4b4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_238a9917eebb4b4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_238a9917eebb4b4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_238a9917eebb4b4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_238a9917eebb4b4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_238a9917eebb4b4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_238a9917eebb4b4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_238a9917eebb4b4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_238a9917eebb4b4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_238a9917eebb4b4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_238a9917eebb4b4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_238a9917eebb4b4c)]
    fn reference_238a9917eebb4b4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_238a9917eebb4b4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af04608a7b991c54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF04608A7B991C54,
        GROUP_NAME,
        "count_pcre_zune_beyondpod_d_d_af04608a7b991c54"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af04608a7b991c54)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af04608a7b991c54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af04608a7b991c54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af04608a7b991c54)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af04608a7b991c54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af04608a7b991c54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af04608a7b991c54)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af04608a7b991c54)]
    #[bench::space_run(args = (8usize), setup = setup_native_af04608a7b991c54)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af04608a7b991c54)]
    #[bench::alternating(args = (10usize), setup = setup_native_af04608a7b991c54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af04608a7b991c54)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af04608a7b991c54)]
    fn native_af04608a7b991c54(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af04608a7b991c54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af04608a7b991c54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF04608A7B991C54,
        GROUP_NAME,
        "count_rust_zune_beyondpod_d_d_af04608a7b991c54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af04608a7b991c54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af04608a7b991c54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af04608a7b991c54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af04608a7b991c54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af04608a7b991c54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af04608a7b991c54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af04608a7b991c54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af04608a7b991c54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af04608a7b991c54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af04608a7b991c54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af04608a7b991c54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af04608a7b991c54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af04608a7b991c54)]
    fn rust_af04608a7b991c54(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af04608a7b991c54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af04608a7b991c54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF04608A7B991C54,
        GROUP_NAME,
        "count_rust_zune_beyondpod_d_d_af04608a7b991c54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af04608a7b991c54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af04608a7b991c54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af04608a7b991c54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af04608a7b991c54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af04608a7b991c54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af04608a7b991c54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af04608a7b991c54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af04608a7b991c54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af04608a7b991c54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af04608a7b991c54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af04608a7b991c54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af04608a7b991c54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af04608a7b991c54)]
    fn reference_af04608a7b991c54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af04608a7b991c54"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93814b9aee521c79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93814B9AEE521C79,
        GROUP_NAME,
        "count_pcre_edgios_edga_d_d_93814b9aee521c79"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93814b9aee521c79)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93814b9aee521c79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93814b9aee521c79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93814b9aee521c79)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93814b9aee521c79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93814b9aee521c79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93814b9aee521c79)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93814b9aee521c79)]
    #[bench::space_run(args = (8usize), setup = setup_native_93814b9aee521c79)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93814b9aee521c79)]
    #[bench::alternating(args = (10usize), setup = setup_native_93814b9aee521c79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93814b9aee521c79)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93814b9aee521c79)]
    fn native_93814b9aee521c79(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93814b9aee521c79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93814b9aee521c79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93814B9AEE521C79,
        GROUP_NAME,
        "count_rust_edgios_edga_d_d_93814b9aee521c79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93814b9aee521c79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93814b9aee521c79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93814b9aee521c79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93814b9aee521c79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93814b9aee521c79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93814b9aee521c79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93814b9aee521c79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93814b9aee521c79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93814b9aee521c79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93814b9aee521c79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93814b9aee521c79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93814b9aee521c79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93814b9aee521c79)]
    fn rust_93814b9aee521c79(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93814b9aee521c79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93814b9aee521c79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93814B9AEE521C79,
        GROUP_NAME,
        "count_rust_edgios_edga_d_d_93814b9aee521c79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93814b9aee521c79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93814b9aee521c79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93814b9aee521c79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93814b9aee521c79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93814b9aee521c79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93814b9aee521c79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93814b9aee521c79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93814b9aee521c79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93814b9aee521c79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93814b9aee521c79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93814b9aee521c79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93814b9aee521c79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93814b9aee521c79)]
    fn reference_93814b9aee521c79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93814b9aee521c79"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1eb25d4d2a682d98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1EB25D4D2A682D98,
        GROUP_NAME,
        "count_pcre_issues_pulls_d_1eb25d4d2a682d98"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1eb25d4d2a682d98)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1eb25d4d2a682d98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1eb25d4d2a682d98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1eb25d4d2a682d98)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1eb25d4d2a682d98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1eb25d4d2a682d98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1eb25d4d2a682d98)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1eb25d4d2a682d98)]
    #[bench::space_run(args = (8usize), setup = setup_native_1eb25d4d2a682d98)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1eb25d4d2a682d98)]
    #[bench::alternating(args = (10usize), setup = setup_native_1eb25d4d2a682d98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1eb25d4d2a682d98)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1eb25d4d2a682d98)]
    fn native_1eb25d4d2a682d98(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1eb25d4d2a682d98"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1eb25d4d2a682d98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1EB25D4D2A682D98,
        GROUP_NAME,
        "count_rust_issues_pulls_d_1eb25d4d2a682d98"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1eb25d4d2a682d98)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1eb25d4d2a682d98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1eb25d4d2a682d98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1eb25d4d2a682d98)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1eb25d4d2a682d98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1eb25d4d2a682d98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1eb25d4d2a682d98)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1eb25d4d2a682d98)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1eb25d4d2a682d98)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1eb25d4d2a682d98)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1eb25d4d2a682d98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1eb25d4d2a682d98)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1eb25d4d2a682d98)]
    fn rust_1eb25d4d2a682d98(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1eb25d4d2a682d98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1eb25d4d2a682d98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EB25D4D2A682D98,
        GROUP_NAME,
        "count_rust_issues_pulls_d_1eb25d4d2a682d98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1eb25d4d2a682d98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1eb25d4d2a682d98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1eb25d4d2a682d98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1eb25d4d2a682d98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1eb25d4d2a682d98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1eb25d4d2a682d98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1eb25d4d2a682d98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1eb25d4d2a682d98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1eb25d4d2a682d98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1eb25d4d2a682d98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1eb25d4d2a682d98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1eb25d4d2a682d98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1eb25d4d2a682d98)]
    fn reference_1eb25d4d2a682d98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1eb25d4d2a682d98"
        );
        std::hint::black_box(result)
    }
    fn setup_native_addb1cc769b72ef0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ADDB1CC769B72EF0,
        GROUP_NAME,
        "count_pcre_pre_pixi_d_d_addb1cc769b72ef0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_addb1cc769b72ef0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_addb1cc769b72ef0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_addb1cc769b72ef0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_addb1cc769b72ef0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_addb1cc769b72ef0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_addb1cc769b72ef0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_addb1cc769b72ef0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_addb1cc769b72ef0)]
    #[bench::space_run(args = (8usize), setup = setup_native_addb1cc769b72ef0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_addb1cc769b72ef0)]
    #[bench::alternating(args = (10usize), setup = setup_native_addb1cc769b72ef0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_addb1cc769b72ef0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_addb1cc769b72ef0)]
    fn native_addb1cc769b72ef0(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_addb1cc769b72ef0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_addb1cc769b72ef0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ADDB1CC769B72EF0,
        GROUP_NAME,
        "count_rust_pre_pixi_d_d_addb1cc769b72ef0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_addb1cc769b72ef0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_addb1cc769b72ef0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_addb1cc769b72ef0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_addb1cc769b72ef0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_addb1cc769b72ef0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_addb1cc769b72ef0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_addb1cc769b72ef0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_addb1cc769b72ef0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_addb1cc769b72ef0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_addb1cc769b72ef0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_addb1cc769b72ef0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_addb1cc769b72ef0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_addb1cc769b72ef0)]
    fn rust_addb1cc769b72ef0(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_addb1cc769b72ef0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_addb1cc769b72ef0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADDB1CC769B72EF0,
        GROUP_NAME,
        "count_rust_pre_pixi_d_d_addb1cc769b72ef0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_addb1cc769b72ef0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_addb1cc769b72ef0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_addb1cc769b72ef0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_addb1cc769b72ef0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_addb1cc769b72ef0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_addb1cc769b72ef0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_addb1cc769b72ef0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_addb1cc769b72ef0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_addb1cc769b72ef0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_addb1cc769b72ef0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_addb1cc769b72ef0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_addb1cc769b72ef0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_addb1cc769b72ef0)]
    fn reference_addb1cc769b72ef0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_addb1cc769b72ef0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_50ebc0b66ae0f021(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_50EBC0B66AE0F021,
        GROUP_NAME,
        "count_pcre_podracer_jpodder_v_d_50ebc0b66ae0f021"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_50ebc0b66ae0f021)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_50ebc0b66ae0f021)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_50ebc0b66ae0f021)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_50ebc0b66ae0f021)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_50ebc0b66ae0f021)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_50ebc0b66ae0f021)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_50ebc0b66ae0f021)]
    #[bench::zero_run(args = (7usize), setup = setup_native_50ebc0b66ae0f021)]
    #[bench::space_run(args = (8usize), setup = setup_native_50ebc0b66ae0f021)]
    #[bench::newline_run(args = (9usize), setup = setup_native_50ebc0b66ae0f021)]
    #[bench::alternating(args = (10usize), setup = setup_native_50ebc0b66ae0f021)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_50ebc0b66ae0f021)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_50ebc0b66ae0f021)]
    fn native_50ebc0b66ae0f021(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_50ebc0b66ae0f021"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50ebc0b66ae0f021(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50EBC0B66AE0F021,
        GROUP_NAME,
        "count_rust_podracer_jpodder_v_d_50ebc0b66ae0f021"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50ebc0b66ae0f021)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50ebc0b66ae0f021)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50ebc0b66ae0f021)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50ebc0b66ae0f021)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50ebc0b66ae0f021)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50ebc0b66ae0f021)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50ebc0b66ae0f021)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50ebc0b66ae0f021)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50ebc0b66ae0f021)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50ebc0b66ae0f021)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50ebc0b66ae0f021)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50ebc0b66ae0f021)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50ebc0b66ae0f021)]
    fn rust_50ebc0b66ae0f021(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50ebc0b66ae0f021"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50ebc0b66ae0f021(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50EBC0B66AE0F021,
        GROUP_NAME,
        "count_rust_podracer_jpodder_v_d_50ebc0b66ae0f021"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50ebc0b66ae0f021)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50ebc0b66ae0f021)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50ebc0b66ae0f021)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50ebc0b66ae0f021)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50ebc0b66ae0f021)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50ebc0b66ae0f021)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50ebc0b66ae0f021)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50ebc0b66ae0f021)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50ebc0b66ae0f021)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50ebc0b66ae0f021)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50ebc0b66ae0f021)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50ebc0b66ae0f021)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50ebc0b66ae0f021)]
    fn reference_50ebc0b66ae0f021(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50ebc0b66ae0f021"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf9631012ac722b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF9631012AC722B5,
        GROUP_NAME,
        "count_pcre_to_from_s_s_cf9631012ac722b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf9631012ac722b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf9631012ac722b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf9631012ac722b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf9631012ac722b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf9631012ac722b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf9631012ac722b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf9631012ac722b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf9631012ac722b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf9631012ac722b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf9631012ac722b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf9631012ac722b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf9631012ac722b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf9631012ac722b5)]
    fn native_cf9631012ac722b5(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf9631012ac722b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf9631012ac722b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF9631012AC722B5,
        GROUP_NAME,
        "count_rust_to_from_s_s_cf9631012ac722b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf9631012ac722b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf9631012ac722b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf9631012ac722b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf9631012ac722b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf9631012ac722b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf9631012ac722b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf9631012ac722b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf9631012ac722b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf9631012ac722b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf9631012ac722b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf9631012ac722b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf9631012ac722b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf9631012ac722b5)]
    fn rust_cf9631012ac722b5(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf9631012ac722b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf9631012ac722b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF9631012AC722B5,
        GROUP_NAME,
        "count_rust_to_from_s_s_cf9631012ac722b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf9631012ac722b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf9631012ac722b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf9631012ac722b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf9631012ac722b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf9631012ac722b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf9631012ac722b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf9631012ac722b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf9631012ac722b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf9631012ac722b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf9631012ac722b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf9631012ac722b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf9631012ac722b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf9631012ac722b5)]
    fn reference_cf9631012ac722b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf9631012ac722b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3ba939d5b7e6005(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3BA939D5B7E6005,
        GROUP_NAME,
        "count_rust_http_https_gitpitch_com_d3ba939d5b7e6005"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3ba939d5b7e6005)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3ba939d5b7e6005)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3ba939d5b7e6005)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3ba939d5b7e6005)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3ba939d5b7e6005)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3ba939d5b7e6005)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3ba939d5b7e6005)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3ba939d5b7e6005)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3ba939d5b7e6005)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3ba939d5b7e6005)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3ba939d5b7e6005)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3ba939d5b7e6005)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3ba939d5b7e6005)]
    fn rust_d3ba939d5b7e6005(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3ba939d5b7e6005"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3ba939d5b7e6005(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3BA939D5B7E6005,
        GROUP_NAME,
        "count_rust_http_https_gitpitch_com_d3ba939d5b7e6005"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3ba939d5b7e6005)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3ba939d5b7e6005)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3ba939d5b7e6005)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3ba939d5b7e6005)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3ba939d5b7e6005)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3ba939d5b7e6005)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3ba939d5b7e6005)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3ba939d5b7e6005)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3ba939d5b7e6005)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3ba939d5b7e6005)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3ba939d5b7e6005)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3ba939d5b7e6005)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3ba939d5b7e6005)]
    fn reference_d3ba939d5b7e6005(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3ba939d5b7e6005"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c700da5d5141e56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C700DA5D5141E56,
        GROUP_NAME,
        "count_pcre_iphone_ipad_ipod_d_4c700da5d5141e56"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c700da5d5141e56)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c700da5d5141e56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c700da5d5141e56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c700da5d5141e56)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c700da5d5141e56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c700da5d5141e56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c700da5d5141e56)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c700da5d5141e56)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c700da5d5141e56)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c700da5d5141e56)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c700da5d5141e56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c700da5d5141e56)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c700da5d5141e56)]
    fn native_4c700da5d5141e56(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c700da5d5141e56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c700da5d5141e56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C700DA5D5141E56,
        GROUP_NAME,
        "count_rust_iphone_ipad_ipod_d_4c700da5d5141e56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c700da5d5141e56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c700da5d5141e56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c700da5d5141e56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c700da5d5141e56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c700da5d5141e56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c700da5d5141e56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c700da5d5141e56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c700da5d5141e56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c700da5d5141e56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c700da5d5141e56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c700da5d5141e56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c700da5d5141e56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c700da5d5141e56)]
    fn rust_4c700da5d5141e56(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c700da5d5141e56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c700da5d5141e56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C700DA5D5141E56,
        GROUP_NAME,
        "count_rust_iphone_ipad_ipod_d_4c700da5d5141e56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c700da5d5141e56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c700da5d5141e56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c700da5d5141e56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c700da5d5141e56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c700da5d5141e56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c700da5d5141e56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c700da5d5141e56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c700da5d5141e56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c700da5d5141e56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c700da5d5141e56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c700da5d5141e56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c700da5d5141e56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c700da5d5141e56)]
    fn reference_4c700da5d5141e56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c700da5d5141e56"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e405b49c90dd03c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E405B49C90DD03C,
        GROUP_NAME,
        "count_pcre_ipod_iphone_ipad_1_4e405b49c90dd03c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e405b49c90dd03c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e405b49c90dd03c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e405b49c90dd03c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e405b49c90dd03c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e405b49c90dd03c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e405b49c90dd03c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e405b49c90dd03c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e405b49c90dd03c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e405b49c90dd03c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e405b49c90dd03c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e405b49c90dd03c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e405b49c90dd03c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e405b49c90dd03c)]
    fn native_4e405b49c90dd03c(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e405b49c90dd03c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e405b49c90dd03c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E405B49C90DD03C,
        GROUP_NAME,
        "count_rust_ipod_iphone_ipad_1_4e405b49c90dd03c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e405b49c90dd03c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e405b49c90dd03c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e405b49c90dd03c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e405b49c90dd03c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e405b49c90dd03c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e405b49c90dd03c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e405b49c90dd03c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e405b49c90dd03c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e405b49c90dd03c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e405b49c90dd03c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e405b49c90dd03c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e405b49c90dd03c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e405b49c90dd03c)]
    fn rust_4e405b49c90dd03c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e405b49c90dd03c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e405b49c90dd03c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E405B49C90DD03C,
        GROUP_NAME,
        "count_rust_ipod_iphone_ipad_1_4e405b49c90dd03c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e405b49c90dd03c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e405b49c90dd03c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e405b49c90dd03c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e405b49c90dd03c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e405b49c90dd03c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e405b49c90dd03c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e405b49c90dd03c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e405b49c90dd03c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e405b49c90dd03c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e405b49c90dd03c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e405b49c90dd03c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e405b49c90dd03c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e405b49c90dd03c)]
    fn reference_4e405b49c90dd03c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e405b49c90dd03c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8c1dc585357362f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8C1DC585357362F,
        GROUP_NAME,
        "count_pcre_ipod_iphone_ipad_1_a8c1dc585357362f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8c1dc585357362f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8c1dc585357362f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8c1dc585357362f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8c1dc585357362f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8c1dc585357362f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8c1dc585357362f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8c1dc585357362f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8c1dc585357362f)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8c1dc585357362f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8c1dc585357362f)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8c1dc585357362f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8c1dc585357362f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8c1dc585357362f)]
    fn native_a8c1dc585357362f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8c1dc585357362f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8c1dc585357362f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8C1DC585357362F,
        GROUP_NAME,
        "count_rust_ipod_iphone_ipad_1_a8c1dc585357362f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8c1dc585357362f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8c1dc585357362f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8c1dc585357362f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8c1dc585357362f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8c1dc585357362f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8c1dc585357362f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8c1dc585357362f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8c1dc585357362f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8c1dc585357362f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8c1dc585357362f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8c1dc585357362f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8c1dc585357362f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8c1dc585357362f)]
    fn rust_a8c1dc585357362f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8c1dc585357362f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8c1dc585357362f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8C1DC585357362F,
        GROUP_NAME,
        "count_rust_ipod_iphone_ipad_1_a8c1dc585357362f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8c1dc585357362f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8c1dc585357362f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8c1dc585357362f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8c1dc585357362f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8c1dc585357362f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8c1dc585357362f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8c1dc585357362f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8c1dc585357362f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8c1dc585357362f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8c1dc585357362f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8c1dc585357362f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8c1dc585357362f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8c1dc585357362f)]
    fn reference_a8c1dc585357362f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8c1dc585357362f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_384e281aa01f7257(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_384E281AA01F7257,
        GROUP_NAME,
        "count_pcre_ipod_iphone_ipad_1_384e281aa01f7257"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_384e281aa01f7257)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_384e281aa01f7257)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_384e281aa01f7257)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_384e281aa01f7257)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_384e281aa01f7257)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_384e281aa01f7257)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_384e281aa01f7257)]
    #[bench::zero_run(args = (7usize), setup = setup_native_384e281aa01f7257)]
    #[bench::space_run(args = (8usize), setup = setup_native_384e281aa01f7257)]
    #[bench::newline_run(args = (9usize), setup = setup_native_384e281aa01f7257)]
    #[bench::alternating(args = (10usize), setup = setup_native_384e281aa01f7257)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_384e281aa01f7257)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_384e281aa01f7257)]
    fn native_384e281aa01f7257(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_384e281aa01f7257"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_384e281aa01f7257(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_384E281AA01F7257,
        GROUP_NAME,
        "count_rust_ipod_iphone_ipad_1_384e281aa01f7257"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_384e281aa01f7257)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_384e281aa01f7257)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_384e281aa01f7257)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_384e281aa01f7257)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_384e281aa01f7257)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_384e281aa01f7257)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_384e281aa01f7257)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_384e281aa01f7257)]
    #[bench::space_run(args = (8usize), setup = setup_rust_384e281aa01f7257)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_384e281aa01f7257)]
    #[bench::alternating(args = (10usize), setup = setup_rust_384e281aa01f7257)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_384e281aa01f7257)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_384e281aa01f7257)]
    fn rust_384e281aa01f7257(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_384e281aa01f7257"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_384e281aa01f7257(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_384E281AA01F7257,
        GROUP_NAME,
        "count_rust_ipod_iphone_ipad_1_384e281aa01f7257"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_384e281aa01f7257)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_384e281aa01f7257)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_384e281aa01f7257)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_384e281aa01f7257)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_384e281aa01f7257)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_384e281aa01f7257)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_384e281aa01f7257)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_384e281aa01f7257)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_384e281aa01f7257)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_384e281aa01f7257)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_384e281aa01f7257)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_384e281aa01f7257)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_384e281aa01f7257)]
    fn reference_384e281aa01f7257(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_384e281aa01f7257"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8548437e3a944fc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8548437E3A944FC7,
        GROUP_NAME,
        "count_pcre_iphone_ipad_ipod_0_8548437e3a944fc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8548437e3a944fc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8548437e3a944fc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8548437e3a944fc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8548437e3a944fc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8548437e3a944fc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8548437e3a944fc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8548437e3a944fc7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8548437e3a944fc7)]
    #[bench::space_run(args = (8usize), setup = setup_native_8548437e3a944fc7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8548437e3a944fc7)]
    #[bench::alternating(args = (10usize), setup = setup_native_8548437e3a944fc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8548437e3a944fc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8548437e3a944fc7)]
    fn native_8548437e3a944fc7(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8548437e3a944fc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8548437e3a944fc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8548437E3A944FC7,
        GROUP_NAME,
        "count_rust_iphone_ipad_ipod_0_8548437e3a944fc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8548437e3a944fc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8548437e3a944fc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8548437e3a944fc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8548437e3a944fc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8548437e3a944fc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8548437e3a944fc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8548437e3a944fc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8548437e3a944fc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8548437e3a944fc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8548437e3a944fc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8548437e3a944fc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8548437e3a944fc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8548437e3a944fc7)]
    fn rust_8548437e3a944fc7(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8548437e3a944fc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8548437e3a944fc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8548437E3A944FC7,
        GROUP_NAME,
        "count_rust_iphone_ipad_ipod_0_8548437e3a944fc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8548437e3a944fc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8548437e3a944fc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8548437e3a944fc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8548437e3a944fc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8548437e3a944fc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8548437e3a944fc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8548437e3a944fc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8548437e3a944fc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8548437e3a944fc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8548437e3a944fc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8548437e3a944fc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8548437e3a944fc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8548437e3a944fc7)]
    fn reference_8548437e3a944fc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8548437e3a944fc7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b2fd8932a5a4025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B2FD8932A5A4025,
        GROUP_NAME,
        "count_pcre_1_true_yes_s_4b2fd8932a5a4025"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b2fd8932a5a4025)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b2fd8932a5a4025)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b2fd8932a5a4025)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b2fd8932a5a4025)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b2fd8932a5a4025)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b2fd8932a5a4025)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b2fd8932a5a4025)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b2fd8932a5a4025)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b2fd8932a5a4025)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b2fd8932a5a4025)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b2fd8932a5a4025)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b2fd8932a5a4025)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b2fd8932a5a4025)]
    fn native_4b2fd8932a5a4025(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b2fd8932a5a4025"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b2fd8932a5a4025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B2FD8932A5A4025,
        GROUP_NAME,
        "count_rust_1_true_yes_s_4b2fd8932a5a4025"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b2fd8932a5a4025)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b2fd8932a5a4025)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b2fd8932a5a4025)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b2fd8932a5a4025)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b2fd8932a5a4025)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b2fd8932a5a4025)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b2fd8932a5a4025)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b2fd8932a5a4025)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b2fd8932a5a4025)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b2fd8932a5a4025)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b2fd8932a5a4025)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b2fd8932a5a4025)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b2fd8932a5a4025)]
    fn rust_4b2fd8932a5a4025(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b2fd8932a5a4025"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b2fd8932a5a4025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B2FD8932A5A4025,
        GROUP_NAME,
        "count_rust_1_true_yes_s_4b2fd8932a5a4025"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b2fd8932a5a4025)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b2fd8932a5a4025)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b2fd8932a5a4025)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b2fd8932a5a4025)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b2fd8932a5a4025)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b2fd8932a5a4025)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b2fd8932a5a4025)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b2fd8932a5a4025)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b2fd8932a5a4025)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b2fd8932a5a4025)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b2fd8932a5a4025)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b2fd8932a5a4025)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b2fd8932a5a4025)]
    fn reference_4b2fd8932a5a4025(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b2fd8932a5a4025"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d08f82847146acf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D08F82847146ACF6,
        GROUP_NAME,
        "count_pcre_var_new_return_s_d08f82847146acf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d08f82847146acf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d08f82847146acf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d08f82847146acf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d08f82847146acf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d08f82847146acf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d08f82847146acf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d08f82847146acf6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d08f82847146acf6)]
    #[bench::space_run(args = (8usize), setup = setup_native_d08f82847146acf6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d08f82847146acf6)]
    #[bench::alternating(args = (10usize), setup = setup_native_d08f82847146acf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d08f82847146acf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d08f82847146acf6)]
    fn native_d08f82847146acf6(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d08f82847146acf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d08f82847146acf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D08F82847146ACF6,
        GROUP_NAME,
        "count_rust_var_new_return_s_d08f82847146acf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d08f82847146acf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d08f82847146acf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d08f82847146acf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d08f82847146acf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d08f82847146acf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d08f82847146acf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d08f82847146acf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d08f82847146acf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d08f82847146acf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d08f82847146acf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d08f82847146acf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d08f82847146acf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d08f82847146acf6)]
    fn rust_d08f82847146acf6(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d08f82847146acf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d08f82847146acf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D08F82847146ACF6,
        GROUP_NAME,
        "count_rust_var_new_return_s_d08f82847146acf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d08f82847146acf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d08f82847146acf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d08f82847146acf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d08f82847146acf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d08f82847146acf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d08f82847146acf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d08f82847146acf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d08f82847146acf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d08f82847146acf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d08f82847146acf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d08f82847146acf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d08f82847146acf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d08f82847146acf6)]
    fn reference_d08f82847146acf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d08f82847146acf6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3a1f508377be89b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3A1F508377BE89B,
        GROUP_NAME,
        "count_pcre_namoroka_shiretoko_minefield_b3a1f508377be89b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3a1f508377be89b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3a1f508377be89b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3a1f508377be89b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3a1f508377be89b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3a1f508377be89b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3a1f508377be89b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3a1f508377be89b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3a1f508377be89b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3a1f508377be89b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3a1f508377be89b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3a1f508377be89b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3a1f508377be89b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3a1f508377be89b)]
    fn native_b3a1f508377be89b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3a1f508377be89b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3a1f508377be89b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3A1F508377BE89B,
        GROUP_NAME,
        "count_rust_namoroka_shiretoko_minefield_b3a1f508377be89b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3a1f508377be89b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3a1f508377be89b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3a1f508377be89b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3a1f508377be89b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3a1f508377be89b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3a1f508377be89b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3a1f508377be89b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3a1f508377be89b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3a1f508377be89b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3a1f508377be89b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3a1f508377be89b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3a1f508377be89b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3a1f508377be89b)]
    fn rust_b3a1f508377be89b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3a1f508377be89b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3a1f508377be89b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3A1F508377BE89B,
        GROUP_NAME,
        "count_rust_namoroka_shiretoko_minefield_b3a1f508377be89b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3a1f508377be89b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3a1f508377be89b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3a1f508377be89b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3a1f508377be89b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3a1f508377be89b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3a1f508377be89b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3a1f508377be89b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3a1f508377be89b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3a1f508377be89b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3a1f508377be89b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3a1f508377be89b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3a1f508377be89b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3a1f508377be89b)]
    fn reference_b3a1f508377be89b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3a1f508377be89b"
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
                criterion::BenchmarkId::new(NATIVE_126602502F25D2A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_126602502f25d2a6(regime);
                    bencher.iter(|| native_126602502f25d2a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_126602502F25D2A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_126602502f25d2a6(regime);
                    bencher.iter(|| rust_126602502f25d2a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_126602502F25D2A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_126602502f25d2a6(regime);
                    bencher.iter(|| reference_126602502f25d2a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F70594A4BB8213BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f70594a4bb8213bc(regime);
                    bencher.iter(|| native_f70594a4bb8213bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F70594A4BB8213BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f70594a4bb8213bc(regime);
                    bencher.iter(|| rust_f70594a4bb8213bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F70594A4BB8213BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f70594a4bb8213bc(regime);
                    bencher.iter(|| reference_f70594a4bb8213bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1068EC756A91ACCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1068ec756a91accc(regime);
                    bencher.iter(|| native_1068ec756a91accc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1068EC756A91ACCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1068ec756a91accc(regime);
                    bencher.iter(|| rust_1068ec756a91accc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1068EC756A91ACCC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1068ec756a91accc(regime);
                    bencher.iter(|| reference_1068ec756a91accc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62ED6E7BEBF4421B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62ed6e7bebf4421b(regime);
                    bencher.iter(|| rust_62ed6e7bebf4421b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62ED6E7BEBF4421B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62ed6e7bebf4421b(regime);
                    bencher.iter(|| reference_62ed6e7bebf4421b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_101049BDB21EE73B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_101049bdb21ee73b(regime);
                    bencher.iter(|| native_101049bdb21ee73b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_101049BDB21EE73B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_101049bdb21ee73b(regime);
                    bencher.iter(|| rust_101049bdb21ee73b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_101049BDB21EE73B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_101049bdb21ee73b(regime);
                    bencher.iter(|| reference_101049bdb21ee73b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5015EBF11B37C3BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5015ebf11b37c3be(regime);
                    bencher.iter(|| rust_5015ebf11b37c3be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5015EBF11B37C3BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5015ebf11b37c3be(regime);
                    bencher.iter(|| reference_5015ebf11b37c3be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FEBD3FB7D476F452.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_febd3fb7d476f452(regime);
                    bencher.iter(|| native_febd3fb7d476f452(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FEBD3FB7D476F452.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_febd3fb7d476f452(regime);
                    bencher.iter(|| rust_febd3fb7d476f452(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEBD3FB7D476F452.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_febd3fb7d476f452(regime);
                    bencher.iter(|| reference_febd3fb7d476f452(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_42F19B76AB6354C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42f19b76ab6354c7(regime);
                    bencher.iter(|| native_42f19b76ab6354c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42F19B76AB6354C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42f19b76ab6354c7(regime);
                    bencher.iter(|| rust_42f19b76ab6354c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42F19B76AB6354C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42f19b76ab6354c7(regime);
                    bencher.iter(|| reference_42f19b76ab6354c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1399D235A5750724.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1399d235a5750724(regime);
                    bencher.iter(|| native_1399d235a5750724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1399D235A5750724.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1399d235a5750724(regime);
                    bencher.iter(|| rust_1399d235a5750724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1399D235A5750724.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1399d235a5750724(regime);
                    bencher.iter(|| reference_1399d235a5750724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A73D020124CB21B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a73d020124cb21b7(regime);
                    bencher.iter(|| native_a73d020124cb21b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A73D020124CB21B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a73d020124cb21b7(regime);
                    bencher.iter(|| rust_a73d020124cb21b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A73D020124CB21B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a73d020124cb21b7(regime);
                    bencher.iter(|| reference_a73d020124cb21b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1011581AA7CE26DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1011581aa7ce26da(regime);
                    bencher.iter(|| native_1011581aa7ce26da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1011581AA7CE26DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1011581aa7ce26da(regime);
                    bencher.iter(|| rust_1011581aa7ce26da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1011581AA7CE26DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1011581aa7ce26da(regime);
                    bencher.iter(|| reference_1011581aa7ce26da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4671ED410A251BC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4671ed410a251bc2(regime);
                    bencher.iter(|| native_4671ed410a251bc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4671ED410A251BC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4671ed410a251bc2(regime);
                    bencher.iter(|| rust_4671ed410a251bc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4671ED410A251BC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4671ed410a251bc2(regime);
                    bencher.iter(|| reference_4671ed410a251bc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B925BF26F7BE9987.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b925bf26f7be9987(regime);
                    bencher.iter(|| native_b925bf26f7be9987(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B925BF26F7BE9987.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b925bf26f7be9987(regime);
                    bencher.iter(|| rust_b925bf26f7be9987(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B925BF26F7BE9987.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b925bf26f7be9987(regime);
                    bencher.iter(|| reference_b925bf26f7be9987(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_277F6D1FCDF16C7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_277f6d1fcdf16c7b(regime);
                    bencher.iter(|| native_277f6d1fcdf16c7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_277F6D1FCDF16C7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_277f6d1fcdf16c7b(regime);
                    bencher.iter(|| rust_277f6d1fcdf16c7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_277F6D1FCDF16C7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_277f6d1fcdf16c7b(regime);
                    bencher.iter(|| reference_277f6d1fcdf16c7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_825F2F0F0FE14CC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_825f2f0f0fe14cc4(regime);
                    bencher.iter(|| native_825f2f0f0fe14cc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_825F2F0F0FE14CC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_825f2f0f0fe14cc4(regime);
                    bencher.iter(|| rust_825f2f0f0fe14cc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_825F2F0F0FE14CC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_825f2f0f0fe14cc4(regime);
                    bencher.iter(|| reference_825f2f0f0fe14cc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3C2B801DCF7FCE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3c2b801dcf7fce9(regime);
                    bencher.iter(|| native_e3c2b801dcf7fce9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3C2B801DCF7FCE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3c2b801dcf7fce9(regime);
                    bencher.iter(|| rust_e3c2b801dcf7fce9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3C2B801DCF7FCE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3c2b801dcf7fce9(regime);
                    bencher.iter(|| reference_e3c2b801dcf7fce9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_238A9917EEBB4B4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_238a9917eebb4b4c(regime);
                    bencher.iter(|| native_238a9917eebb4b4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_238A9917EEBB4B4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_238a9917eebb4b4c(regime);
                    bencher.iter(|| rust_238a9917eebb4b4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_238A9917EEBB4B4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_238a9917eebb4b4c(regime);
                    bencher.iter(|| reference_238a9917eebb4b4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF04608A7B991C54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af04608a7b991c54(regime);
                    bencher.iter(|| native_af04608a7b991c54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF04608A7B991C54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af04608a7b991c54(regime);
                    bencher.iter(|| rust_af04608a7b991c54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF04608A7B991C54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af04608a7b991c54(regime);
                    bencher.iter(|| reference_af04608a7b991c54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93814B9AEE521C79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93814b9aee521c79(regime);
                    bencher.iter(|| native_93814b9aee521c79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93814B9AEE521C79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93814b9aee521c79(regime);
                    bencher.iter(|| rust_93814b9aee521c79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93814B9AEE521C79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93814b9aee521c79(regime);
                    bencher.iter(|| reference_93814b9aee521c79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1EB25D4D2A682D98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1eb25d4d2a682d98(regime);
                    bencher.iter(|| native_1eb25d4d2a682d98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EB25D4D2A682D98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1eb25d4d2a682d98(regime);
                    bencher.iter(|| rust_1eb25d4d2a682d98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EB25D4D2A682D98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1eb25d4d2a682d98(regime);
                    bencher.iter(|| reference_1eb25d4d2a682d98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ADDB1CC769B72EF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_addb1cc769b72ef0(regime);
                    bencher.iter(|| native_addb1cc769b72ef0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADDB1CC769B72EF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_addb1cc769b72ef0(regime);
                    bencher.iter(|| rust_addb1cc769b72ef0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADDB1CC769B72EF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_addb1cc769b72ef0(regime);
                    bencher.iter(|| reference_addb1cc769b72ef0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_50EBC0B66AE0F021.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_50ebc0b66ae0f021(regime);
                    bencher.iter(|| native_50ebc0b66ae0f021(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50EBC0B66AE0F021.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50ebc0b66ae0f021(regime);
                    bencher.iter(|| rust_50ebc0b66ae0f021(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50EBC0B66AE0F021.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50ebc0b66ae0f021(regime);
                    bencher.iter(|| reference_50ebc0b66ae0f021(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF9631012AC722B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf9631012ac722b5(regime);
                    bencher.iter(|| native_cf9631012ac722b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF9631012AC722B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf9631012ac722b5(regime);
                    bencher.iter(|| rust_cf9631012ac722b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF9631012AC722B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf9631012ac722b5(regime);
                    bencher.iter(|| reference_cf9631012ac722b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3BA939D5B7E6005.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3ba939d5b7e6005(regime);
                    bencher.iter(|| rust_d3ba939d5b7e6005(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3BA939D5B7E6005.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3ba939d5b7e6005(regime);
                    bencher.iter(|| reference_d3ba939d5b7e6005(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C700DA5D5141E56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c700da5d5141e56(regime);
                    bencher.iter(|| native_4c700da5d5141e56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C700DA5D5141E56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c700da5d5141e56(regime);
                    bencher.iter(|| rust_4c700da5d5141e56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C700DA5D5141E56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c700da5d5141e56(regime);
                    bencher.iter(|| reference_4c700da5d5141e56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E405B49C90DD03C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e405b49c90dd03c(regime);
                    bencher.iter(|| native_4e405b49c90dd03c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E405B49C90DD03C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e405b49c90dd03c(regime);
                    bencher.iter(|| rust_4e405b49c90dd03c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E405B49C90DD03C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e405b49c90dd03c(regime);
                    bencher.iter(|| reference_4e405b49c90dd03c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8C1DC585357362F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8c1dc585357362f(regime);
                    bencher.iter(|| native_a8c1dc585357362f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8C1DC585357362F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8c1dc585357362f(regime);
                    bencher.iter(|| rust_a8c1dc585357362f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8C1DC585357362F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8c1dc585357362f(regime);
                    bencher.iter(|| reference_a8c1dc585357362f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_384E281AA01F7257.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_384e281aa01f7257(regime);
                    bencher.iter(|| native_384e281aa01f7257(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_384E281AA01F7257.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_384e281aa01f7257(regime);
                    bencher.iter(|| rust_384e281aa01f7257(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_384E281AA01F7257.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_384e281aa01f7257(regime);
                    bencher.iter(|| reference_384e281aa01f7257(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8548437E3A944FC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8548437e3a944fc7(regime);
                    bencher.iter(|| native_8548437e3a944fc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8548437E3A944FC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8548437e3a944fc7(regime);
                    bencher.iter(|| rust_8548437e3a944fc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8548437E3A944FC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8548437e3a944fc7(regime);
                    bencher.iter(|| reference_8548437e3a944fc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B2FD8932A5A4025.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b2fd8932a5a4025(regime);
                    bencher.iter(|| native_4b2fd8932a5a4025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B2FD8932A5A4025.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b2fd8932a5a4025(regime);
                    bencher.iter(|| rust_4b2fd8932a5a4025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B2FD8932A5A4025.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b2fd8932a5a4025(regime);
                    bencher.iter(|| reference_4b2fd8932a5a4025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D08F82847146ACF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d08f82847146acf6(regime);
                    bencher.iter(|| native_d08f82847146acf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D08F82847146ACF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d08f82847146acf6(regime);
                    bencher.iter(|| rust_d08f82847146acf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D08F82847146ACF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d08f82847146acf6(regime);
                    bencher.iter(|| reference_d08f82847146acf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3A1F508377BE89B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3a1f508377be89b(regime);
                    bencher.iter(|| native_b3a1f508377be89b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3A1F508377BE89B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3a1f508377be89b(regime);
                    bencher.iter(|| rust_b3a1f508377be89b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3A1F508377BE89B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3a1f508377be89b(regime);
                    bencher.iter(|| reference_b3a1f508377be89b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_126602502F25D2A6 , RUST_126602502F25D2A6 , REFERENCE_126602502F25D2A6 , NATIVE_F70594A4BB8213BC , RUST_F70594A4BB8213BC , REFERENCE_F70594A4BB8213BC , NATIVE_1068EC756A91ACCC , RUST_1068EC756A91ACCC , REFERENCE_1068EC756A91ACCC , RUST_62ED6E7BEBF4421B , REFERENCE_62ED6E7BEBF4421B , NATIVE_101049BDB21EE73B , RUST_101049BDB21EE73B , REFERENCE_101049BDB21EE73B , RUST_5015EBF11B37C3BE , REFERENCE_5015EBF11B37C3BE , NATIVE_FEBD3FB7D476F452 , RUST_FEBD3FB7D476F452 , REFERENCE_FEBD3FB7D476F452 , NATIVE_42F19B76AB6354C7 , RUST_42F19B76AB6354C7 , REFERENCE_42F19B76AB6354C7 , NATIVE_1399D235A5750724 , RUST_1399D235A5750724 , REFERENCE_1399D235A5750724 , NATIVE_A73D020124CB21B7 , RUST_A73D020124CB21B7 , REFERENCE_A73D020124CB21B7 , NATIVE_1011581AA7CE26DA , RUST_1011581AA7CE26DA , REFERENCE_1011581AA7CE26DA , NATIVE_4671ED410A251BC2 , RUST_4671ED410A251BC2 , REFERENCE_4671ED410A251BC2 , NATIVE_B925BF26F7BE9987 , RUST_B925BF26F7BE9987 , REFERENCE_B925BF26F7BE9987 , NATIVE_277F6D1FCDF16C7B , RUST_277F6D1FCDF16C7B , REFERENCE_277F6D1FCDF16C7B , NATIVE_825F2F0F0FE14CC4 , RUST_825F2F0F0FE14CC4 , REFERENCE_825F2F0F0FE14CC4 , NATIVE_E3C2B801DCF7FCE9 , RUST_E3C2B801DCF7FCE9 , REFERENCE_E3C2B801DCF7FCE9 , NATIVE_238A9917EEBB4B4C , RUST_238A9917EEBB4B4C , REFERENCE_238A9917EEBB4B4C , NATIVE_AF04608A7B991C54 , RUST_AF04608A7B991C54 , REFERENCE_AF04608A7B991C54 , NATIVE_93814B9AEE521C79 , RUST_93814B9AEE521C79 , REFERENCE_93814B9AEE521C79 , NATIVE_1EB25D4D2A682D98 , RUST_1EB25D4D2A682D98 , REFERENCE_1EB25D4D2A682D98 , NATIVE_ADDB1CC769B72EF0 , RUST_ADDB1CC769B72EF0 , REFERENCE_ADDB1CC769B72EF0 , NATIVE_50EBC0B66AE0F021 , RUST_50EBC0B66AE0F021 , REFERENCE_50EBC0B66AE0F021 , NATIVE_CF9631012AC722B5 , RUST_CF9631012AC722B5 , REFERENCE_CF9631012AC722B5 , RUST_D3BA939D5B7E6005 , REFERENCE_D3BA939D5B7E6005 , NATIVE_4C700DA5D5141E56 , RUST_4C700DA5D5141E56 , REFERENCE_4C700DA5D5141E56 , NATIVE_4E405B49C90DD03C , RUST_4E405B49C90DD03C , REFERENCE_4E405B49C90DD03C , NATIVE_A8C1DC585357362F , RUST_A8C1DC585357362F , REFERENCE_A8C1DC585357362F , NATIVE_384E281AA01F7257 , RUST_384E281AA01F7257 , REFERENCE_384E281AA01F7257 , NATIVE_8548437E3A944FC7 , RUST_8548437E3A944FC7 , REFERENCE_8548437E3A944FC7 , NATIVE_4B2FD8932A5A4025 , RUST_4B2FD8932A5A4025 , REFERENCE_4B2FD8932A5A4025 , NATIVE_D08F82847146ACF6 , RUST_D08F82847146ACF6 , REFERENCE_D08F82847146ACF6 , NATIVE_B3A1F508377BE89B , RUST_B3A1F508377BE89B , REFERENCE_B3A1F508377BE89B] , } , } ,);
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
