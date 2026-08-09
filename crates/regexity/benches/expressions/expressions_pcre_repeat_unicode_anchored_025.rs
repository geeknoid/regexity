//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_025";
regexity::regex!(Native0, "\\btouch\\(\\$[^,]{1,30},", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\btouch\\(\\$[^,]{1,30},", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\beval[\\s\\(]{1,20}request[.\\(\\[]",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\beval[\\s\\(]{1,20}request[.\\(\\[]",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\bloading\\s*=", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\bloading\\s*=", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\bCoversClass\\s*\\(", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\bCoversClass\\s*\\(", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\bdecoding\\s*=", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\bdecoding\\s*=", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\bfetchpriority\\s*=", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\bfetchpriority\\s*=", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\bVERSION\\s*=\\s*[\"']([^\"']+)[\"']",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\bVERSION\\s*=\\s*[\"']([^\"']+)[\"']",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\bspec\\.version\\s*=\\s*[\"']([^\"']+)[\"']",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\bspec\\.version\\s*=\\s*[\"']([^\"']+)[\"']",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\bs\\.version\\s*=\\s*[\"']([^\"']+)[\"']",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\bs\\.version\\s*=\\s*[\"']([^\"']+)[\"']",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\bversion\\s*=\\s*[\"']([^\"']+)[\"']\\.freeze",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\bversion\\s*=\\s*[\"']([^\"']+)[\"']\\.freeze",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\bUSCC[_\\-]?([^ ;/\\)]+)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\bUSCC[_\\-]?([^ ;/\\)]+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\bpreg_replace[\\t ]{0,500}\\([^\\)]{1,100}\\/e",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\bpreg_replace[\\t ]{0,500}\\([^\\)]{1,100}\\/e",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\bmb_ereg_replace[\\t ]{0,500}\\([^\\)]{1,100}'e'",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\bmb_ereg_replace[\\t ]{0,500}\\([^\\)]{1,100}'e'",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\bpreg_filter[\\t ]{0,500}\\([^\\)]{1,100}\\/e",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\bpreg_filter[\\t ]{0,500}\\([^\\)]{1,100}\\/e",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\bmb_eregi_replace[\\t ]{0,500}\\([^\\)]{1,100}'e'",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\bmb_eregi_replace[\\t ]{0,500}\\([^\\)]{1,100}'e'",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\bshell_exec[\\t ]{0,500}\\([^)]",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\bshell_exec[\\t ]{0,500}\\([^)]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\bsystem[\\t ]{0,500}\\([^)]", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\bsystem[\\t ]{0,500}\\([^)]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\bexec[\\t ]{0,500}\\([^)]", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\bexec[\\t ]{0,500}\\([^)]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\bpopen[\\t ]{0,500}\\([^)]", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\bpopen[\\t ]{0,500}\\([^)]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\bpassthru[\\t ]{0,500}\\([^)]", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\bpassthru[\\t ]{0,500}\\([^)]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\bproc_open[\\t ]{0,500}\\([^)]", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\bproc_open[\\t ]{0,500}\\([^)]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\bcreate_function[\\t ]{0,500}\\([^)]",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\bcreate_function[\\t ]{0,500}\\([^)]",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\bassert[\\t ]{0,500}\\([^)0]", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\bassert[\\t ]{0,500}\\([^)0]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\bassert[\\n\\t ]{0,500}\\([^)0]",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\bassert[\\n\\t ]{0,500}\\([^)0]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\bReflectionFunction[\\t ]{0,500}\\([^)]",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\bReflectionFunction[\\t ]{0,500}\\([^)]",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\bpcntl_exec[\\t ]{0,500}\\([^)]",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\bpcntl_exec[\\t ]{0,500}\\([^)]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\beval[\\t ]{0,500}\\([^)]", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\beval[\\t ]{0,500}\\([^)]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\beval_r\\s{0,20}\\(Request\\(", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\beval_r\\s{0,20}\\(Request\\(", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\bexecute\\s?\\(", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\bexecute\\s?\\(", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\bSmartWatch {0,2}\\( {0,2}([^;]{1,200}) {0,2}; {0,2}([^;]{1,200}) {0,2};",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\bSmartWatch {0,2}\\( {0,2}([^;]{1,200}) {0,2}; {0,2}([^;]{1,200}) {0,2};",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(?i)data\\b.*?;", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(?i)data\\b.*?;", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[+-]\\d+:?\\d+$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[+-]\\d+:?\\d+$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7997usize,
        id: "82798c2c56c7445e",
        pattern: "\\btouch\\(\\$[^,]{1,30},",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7896usize,
        id: "4a4839a7b9279d97",
        pattern: "\\beval[\\s\\(]{1,20}request[.\\(\\[]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7932usize,
        id: "412d8d0dbc8a49d9",
        pattern: "\\bloading\\s*=",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/pluggable.php",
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
        index: 7767usize,
        id: "5ad5926bf7ceb4d2",
        pattern: "\\bCoversClass\\s*\\(",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/Danger/Rules/SingleCoversClassInTests.php",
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
        index: 7889usize,
        id: "954dc71d75d8ffee",
        pattern: "\\bdecoding\\s*=",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/pluggable.php",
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
        index: 7909usize,
        id: "a74e24eaa09811e5",
        pattern: "\\bfetchpriority\\s*=",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/pluggable.php",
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
        index: 7813usize,
        id: "4184857b902e4c9f",
        pattern: "\\bVERSION\\s*=\\s*[\"']([^\"']+)[\"']",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/.buildkite/scripts/snyk/artifact-scan/extract_versions.rb",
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
        index: 7980usize,
        id: "6c6c203bfcda7ab6",
        pattern: "\\bspec\\.version\\s*=\\s*[\"']([^\"']+)[\"']",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/.buildkite/scripts/snyk/artifact-scan/extract_versions.rb",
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
        index: 7968usize,
        id: "8d0c363c55773f52",
        pattern: "\\bs\\.version\\s*=\\s*[\"']([^\"']+)[\"']",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/.buildkite/scripts/snyk/artifact-scan/extract_versions.rb",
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
        index: 8005usize,
        id: "10eb7589ef1974f2",
        pattern: "\\bversion\\s*=\\s*[\"']([^\"']+)[\"']\\.freeze",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/.buildkite/scripts/snyk/artifact-scan/extract_versions.rb",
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
        index: 7811usize,
        id: "343b8108313873c9",
        pattern: "\\bUSCC[_\\-]?([^ ;/\\)]+)",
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
        index: 7956usize,
        id: "112d1ee47954baa6",
        pattern: "\\bpreg_replace[\\t ]{0,500}\\([^\\)]{1,100}\\/e",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7933usize,
        id: "3b5efec9ca37c096",
        pattern: "\\bmb_ereg_replace[\\t ]{0,500}\\([^\\)]{1,100}'e'",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7954usize,
        id: "8909144d8ef04ae0",
        pattern: "\\bpreg_filter[\\t ]{0,500}\\([^\\)]{1,100}\\/e",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7935usize,
        id: "fb0595510075821b",
        pattern: "\\bmb_eregi_replace[\\t ]{0,500}\\([^\\)]{1,100}'e'",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7977usize,
        id: "47ac4669bb506cd3",
        pattern: "\\bshell_exec[\\t ]{0,500}\\([^)]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7989usize,
        id: "5d83f906f02ef298",
        pattern: "\\bsystem[\\t ]{0,500}\\([^)]",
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
        index: 7903usize,
        id: "61aab3c7ac56714c",
        pattern: "\\bexec[\\t ]{0,500}\\([^)]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7951usize,
        id: "6cffa10127a5e8bf",
        pattern: "\\bpopen[\\t ]{0,500}\\([^)]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7947usize,
        id: "770b4e72e4c33c61",
        pattern: "\\bpassthru[\\t ]{0,500}\\([^)]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7961usize,
        id: "81228bb741f451ea",
        pattern: "\\bproc_open[\\t ]{0,500}\\([^)]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7888usize,
        id: "99fb85b00c95236a",
        pattern: "\\bcreate_function[\\t ]{0,500}\\([^)]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7880usize,
        id: "a82149a22c13d1cf",
        pattern: "\\bassert[\\t ]{0,500}\\([^)0]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7879usize,
        id: "c0ebfc21506ce05d",
        pattern: "\\bassert[\\n\\t ]{0,500}\\([^)0]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7801usize,
        id: "d862259dfade8b78",
        pattern: "\\bReflectionFunction[\\t ]{0,500}\\([^)]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7949usize,
        id: "e20c6726edab7c52",
        pattern: "\\bpcntl_exec[\\t ]{0,500}\\([^)]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7897usize,
        id: "e88b4b92102c57d3",
        pattern: "\\beval[\\t ]{0,500}\\([^)]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7901usize,
        id: "03e6e4c34f80873c",
        pattern: "\\beval_r\\s{0,20}\\(Request\\(",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7905usize,
        id: "4b0dd50b537bc3a4",
        pattern: "\\bexecute\\s?\\(",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7808usize,
        id: "b436d40ea1886a43",
        pattern: "\\bSmartWatch {0,2}\\( {0,2}([^;]{1,200}) {0,2}; {0,2}([^;]{1,200}) {0,2};",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 1590usize,
        id: "f6d6c1995589cd0e",
        pattern: "(?i)data\\b.*?;",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sassoftware/vscode-sas-extension/blob/e9d293261f0415de663af643374e52c92c7bf719/syntaxes/sas.tmLanguage.json",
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
        index: 5411usize,
        id: "ce1072484839cff2",
        pattern: "[+-]\\d+:?\\d+$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/rest-api.php",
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
    fn setup_rust_82798c2c56c7445e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82798C2C56C7445E,
        GROUP_NAME,
        "count_rust_btouch_1_30_82798c2c56c7445e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82798c2c56c7445e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82798c2c56c7445e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82798c2c56c7445e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82798c2c56c7445e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82798c2c56c7445e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82798c2c56c7445e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82798c2c56c7445e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82798c2c56c7445e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82798c2c56c7445e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82798c2c56c7445e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82798c2c56c7445e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82798c2c56c7445e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82798c2c56c7445e)]
    fn rust_82798c2c56c7445e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82798c2c56c7445e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82798c2c56c7445e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82798C2C56C7445E,
        GROUP_NAME,
        "count_rust_btouch_1_30_82798c2c56c7445e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82798c2c56c7445e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82798c2c56c7445e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82798c2c56c7445e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82798c2c56c7445e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82798c2c56c7445e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82798c2c56c7445e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82798c2c56c7445e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82798c2c56c7445e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82798c2c56c7445e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82798c2c56c7445e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82798c2c56c7445e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82798c2c56c7445e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82798c2c56c7445e)]
    fn reference_82798c2c56c7445e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82798c2c56c7445e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a4839a7b9279d97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A4839A7B9279D97,
        GROUP_NAME,
        "count_rust_beval_s_1_20_4a4839a7b9279d97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a4839a7b9279d97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a4839a7b9279d97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a4839a7b9279d97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a4839a7b9279d97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a4839a7b9279d97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a4839a7b9279d97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a4839a7b9279d97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a4839a7b9279d97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a4839a7b9279d97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a4839a7b9279d97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a4839a7b9279d97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a4839a7b9279d97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a4839a7b9279d97)]
    fn rust_4a4839a7b9279d97(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a4839a7b9279d97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a4839a7b9279d97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A4839A7B9279D97,
        GROUP_NAME,
        "count_rust_beval_s_1_20_4a4839a7b9279d97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a4839a7b9279d97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a4839a7b9279d97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a4839a7b9279d97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a4839a7b9279d97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a4839a7b9279d97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a4839a7b9279d97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a4839a7b9279d97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a4839a7b9279d97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a4839a7b9279d97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a4839a7b9279d97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a4839a7b9279d97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a4839a7b9279d97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a4839a7b9279d97)]
    fn reference_4a4839a7b9279d97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a4839a7b9279d97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_412d8d0dbc8a49d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_412D8D0DBC8A49D9,
        GROUP_NAME,
        "count_rust_bloading_s_412d8d0dbc8a49d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_412d8d0dbc8a49d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_412d8d0dbc8a49d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_412d8d0dbc8a49d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_412d8d0dbc8a49d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_412d8d0dbc8a49d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_412d8d0dbc8a49d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_412d8d0dbc8a49d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_412d8d0dbc8a49d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_412d8d0dbc8a49d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_412d8d0dbc8a49d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_412d8d0dbc8a49d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_412d8d0dbc8a49d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_412d8d0dbc8a49d9)]
    fn rust_412d8d0dbc8a49d9(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_412d8d0dbc8a49d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_412d8d0dbc8a49d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_412D8D0DBC8A49D9,
        GROUP_NAME,
        "count_rust_bloading_s_412d8d0dbc8a49d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_412d8d0dbc8a49d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_412d8d0dbc8a49d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_412d8d0dbc8a49d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_412d8d0dbc8a49d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_412d8d0dbc8a49d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_412d8d0dbc8a49d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_412d8d0dbc8a49d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_412d8d0dbc8a49d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_412d8d0dbc8a49d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_412d8d0dbc8a49d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_412d8d0dbc8a49d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_412d8d0dbc8a49d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_412d8d0dbc8a49d9)]
    fn reference_412d8d0dbc8a49d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_412d8d0dbc8a49d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ad5926bf7ceb4d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5AD5926BF7CEB4D2,
        GROUP_NAME,
        "count_rust_bcoversclass_s_5ad5926bf7ceb4d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ad5926bf7ceb4d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ad5926bf7ceb4d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ad5926bf7ceb4d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ad5926bf7ceb4d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ad5926bf7ceb4d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ad5926bf7ceb4d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ad5926bf7ceb4d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ad5926bf7ceb4d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ad5926bf7ceb4d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ad5926bf7ceb4d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ad5926bf7ceb4d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ad5926bf7ceb4d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ad5926bf7ceb4d2)]
    fn rust_5ad5926bf7ceb4d2(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ad5926bf7ceb4d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ad5926bf7ceb4d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AD5926BF7CEB4D2,
        GROUP_NAME,
        "count_rust_bcoversclass_s_5ad5926bf7ceb4d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ad5926bf7ceb4d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ad5926bf7ceb4d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ad5926bf7ceb4d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ad5926bf7ceb4d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ad5926bf7ceb4d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ad5926bf7ceb4d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ad5926bf7ceb4d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ad5926bf7ceb4d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ad5926bf7ceb4d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ad5926bf7ceb4d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ad5926bf7ceb4d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ad5926bf7ceb4d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ad5926bf7ceb4d2)]
    fn reference_5ad5926bf7ceb4d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ad5926bf7ceb4d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_954dc71d75d8ffee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_954DC71D75D8FFEE,
        GROUP_NAME,
        "count_rust_bdecoding_s_954dc71d75d8ffee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_954dc71d75d8ffee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_954dc71d75d8ffee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_954dc71d75d8ffee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_954dc71d75d8ffee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_954dc71d75d8ffee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_954dc71d75d8ffee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_954dc71d75d8ffee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_954dc71d75d8ffee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_954dc71d75d8ffee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_954dc71d75d8ffee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_954dc71d75d8ffee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_954dc71d75d8ffee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_954dc71d75d8ffee)]
    fn rust_954dc71d75d8ffee(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_954dc71d75d8ffee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_954dc71d75d8ffee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_954DC71D75D8FFEE,
        GROUP_NAME,
        "count_rust_bdecoding_s_954dc71d75d8ffee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_954dc71d75d8ffee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_954dc71d75d8ffee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_954dc71d75d8ffee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_954dc71d75d8ffee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_954dc71d75d8ffee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_954dc71d75d8ffee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_954dc71d75d8ffee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_954dc71d75d8ffee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_954dc71d75d8ffee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_954dc71d75d8ffee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_954dc71d75d8ffee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_954dc71d75d8ffee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_954dc71d75d8ffee)]
    fn reference_954dc71d75d8ffee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_954dc71d75d8ffee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a74e24eaa09811e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A74E24EAA09811E5,
        GROUP_NAME,
        "count_rust_bfetchpriority_s_a74e24eaa09811e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a74e24eaa09811e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a74e24eaa09811e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a74e24eaa09811e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a74e24eaa09811e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a74e24eaa09811e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a74e24eaa09811e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a74e24eaa09811e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a74e24eaa09811e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a74e24eaa09811e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a74e24eaa09811e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a74e24eaa09811e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a74e24eaa09811e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a74e24eaa09811e5)]
    fn rust_a74e24eaa09811e5(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a74e24eaa09811e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a74e24eaa09811e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A74E24EAA09811E5,
        GROUP_NAME,
        "count_rust_bfetchpriority_s_a74e24eaa09811e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a74e24eaa09811e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a74e24eaa09811e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a74e24eaa09811e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a74e24eaa09811e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a74e24eaa09811e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a74e24eaa09811e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a74e24eaa09811e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a74e24eaa09811e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a74e24eaa09811e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a74e24eaa09811e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a74e24eaa09811e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a74e24eaa09811e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a74e24eaa09811e5)]
    fn reference_a74e24eaa09811e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a74e24eaa09811e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4184857b902e4c9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4184857B902E4C9F,
        GROUP_NAME,
        "count_rust_bversion_s_s_4184857b902e4c9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4184857b902e4c9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4184857b902e4c9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4184857b902e4c9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4184857b902e4c9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4184857b902e4c9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4184857b902e4c9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4184857b902e4c9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4184857b902e4c9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4184857b902e4c9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4184857b902e4c9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4184857b902e4c9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4184857b902e4c9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4184857b902e4c9f)]
    fn rust_4184857b902e4c9f(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4184857b902e4c9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4184857b902e4c9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4184857B902E4C9F,
        GROUP_NAME,
        "count_rust_bversion_s_s_4184857b902e4c9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4184857b902e4c9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4184857b902e4c9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4184857b902e4c9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4184857b902e4c9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4184857b902e4c9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4184857b902e4c9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4184857b902e4c9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4184857b902e4c9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4184857b902e4c9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4184857b902e4c9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4184857b902e4c9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4184857b902e4c9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4184857b902e4c9f)]
    fn reference_4184857b902e4c9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4184857b902e4c9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c6c203bfcda7ab6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C6C203BFCDA7AB6,
        GROUP_NAME,
        "count_rust_bspec_version_s_s_6c6c203bfcda7ab6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c6c203bfcda7ab6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c6c203bfcda7ab6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c6c203bfcda7ab6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c6c203bfcda7ab6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c6c203bfcda7ab6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c6c203bfcda7ab6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c6c203bfcda7ab6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c6c203bfcda7ab6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c6c203bfcda7ab6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c6c203bfcda7ab6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c6c203bfcda7ab6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c6c203bfcda7ab6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c6c203bfcda7ab6)]
    fn rust_6c6c203bfcda7ab6(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c6c203bfcda7ab6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c6c203bfcda7ab6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C6C203BFCDA7AB6,
        GROUP_NAME,
        "count_rust_bspec_version_s_s_6c6c203bfcda7ab6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c6c203bfcda7ab6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c6c203bfcda7ab6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c6c203bfcda7ab6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c6c203bfcda7ab6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c6c203bfcda7ab6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c6c203bfcda7ab6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c6c203bfcda7ab6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c6c203bfcda7ab6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c6c203bfcda7ab6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c6c203bfcda7ab6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c6c203bfcda7ab6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c6c203bfcda7ab6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c6c203bfcda7ab6)]
    fn reference_6c6c203bfcda7ab6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c6c203bfcda7ab6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d0c363c55773f52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D0C363C55773F52,
        GROUP_NAME,
        "count_rust_bs_version_s_s_8d0c363c55773f52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d0c363c55773f52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d0c363c55773f52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d0c363c55773f52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d0c363c55773f52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d0c363c55773f52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d0c363c55773f52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d0c363c55773f52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d0c363c55773f52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d0c363c55773f52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d0c363c55773f52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d0c363c55773f52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d0c363c55773f52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d0c363c55773f52)]
    fn rust_8d0c363c55773f52(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d0c363c55773f52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d0c363c55773f52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D0C363C55773F52,
        GROUP_NAME,
        "count_rust_bs_version_s_s_8d0c363c55773f52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d0c363c55773f52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d0c363c55773f52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d0c363c55773f52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d0c363c55773f52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d0c363c55773f52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d0c363c55773f52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d0c363c55773f52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d0c363c55773f52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d0c363c55773f52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d0c363c55773f52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d0c363c55773f52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d0c363c55773f52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d0c363c55773f52)]
    fn reference_8d0c363c55773f52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d0c363c55773f52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10eb7589ef1974f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10EB7589EF1974F2,
        GROUP_NAME,
        "count_rust_bversion_s_s_freeze_10eb7589ef1974f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10eb7589ef1974f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10eb7589ef1974f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10eb7589ef1974f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10eb7589ef1974f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10eb7589ef1974f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10eb7589ef1974f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10eb7589ef1974f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10eb7589ef1974f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10eb7589ef1974f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10eb7589ef1974f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10eb7589ef1974f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10eb7589ef1974f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10eb7589ef1974f2)]
    fn rust_10eb7589ef1974f2(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10eb7589ef1974f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10eb7589ef1974f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10EB7589EF1974F2,
        GROUP_NAME,
        "count_rust_bversion_s_s_freeze_10eb7589ef1974f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10eb7589ef1974f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10eb7589ef1974f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10eb7589ef1974f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10eb7589ef1974f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10eb7589ef1974f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10eb7589ef1974f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10eb7589ef1974f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10eb7589ef1974f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10eb7589ef1974f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10eb7589ef1974f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10eb7589ef1974f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10eb7589ef1974f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10eb7589ef1974f2)]
    fn reference_10eb7589ef1974f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10eb7589ef1974f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_343b8108313873c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_343B8108313873C9, GROUP_NAME, "count_rust_buscc_343b8108313873c9")]
    #[bench::empty(args = (0usize), setup = setup_rust_343b8108313873c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_343b8108313873c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_343b8108313873c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_343b8108313873c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_343b8108313873c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_343b8108313873c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_343b8108313873c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_343b8108313873c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_343b8108313873c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_343b8108313873c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_343b8108313873c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_343b8108313873c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_343b8108313873c9)]
    fn rust_343b8108313873c9(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_343b8108313873c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_343b8108313873c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_343B8108313873C9,
        GROUP_NAME,
        "count_rust_buscc_343b8108313873c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_343b8108313873c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_343b8108313873c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_343b8108313873c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_343b8108313873c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_343b8108313873c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_343b8108313873c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_343b8108313873c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_343b8108313873c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_343b8108313873c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_343b8108313873c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_343b8108313873c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_343b8108313873c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_343b8108313873c9)]
    fn reference_343b8108313873c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_343b8108313873c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_112d1ee47954baa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_112D1EE47954BAA6,
        GROUP_NAME,
        "count_rust_bpreg_replace_t_0_112d1ee47954baa6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_112d1ee47954baa6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_112d1ee47954baa6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_112d1ee47954baa6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_112d1ee47954baa6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_112d1ee47954baa6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_112d1ee47954baa6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_112d1ee47954baa6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_112d1ee47954baa6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_112d1ee47954baa6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_112d1ee47954baa6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_112d1ee47954baa6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_112d1ee47954baa6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_112d1ee47954baa6)]
    fn rust_112d1ee47954baa6(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_112d1ee47954baa6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_112d1ee47954baa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_112D1EE47954BAA6,
        GROUP_NAME,
        "count_rust_bpreg_replace_t_0_112d1ee47954baa6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_112d1ee47954baa6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_112d1ee47954baa6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_112d1ee47954baa6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_112d1ee47954baa6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_112d1ee47954baa6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_112d1ee47954baa6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_112d1ee47954baa6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_112d1ee47954baa6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_112d1ee47954baa6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_112d1ee47954baa6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_112d1ee47954baa6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_112d1ee47954baa6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_112d1ee47954baa6)]
    fn reference_112d1ee47954baa6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_112d1ee47954baa6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b5efec9ca37c096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B5EFEC9CA37C096,
        GROUP_NAME,
        "count_rust_bmb_ereg_replace_t_3b5efec9ca37c096"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b5efec9ca37c096)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b5efec9ca37c096)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b5efec9ca37c096)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b5efec9ca37c096)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b5efec9ca37c096)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b5efec9ca37c096)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b5efec9ca37c096)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b5efec9ca37c096)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b5efec9ca37c096)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b5efec9ca37c096)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b5efec9ca37c096)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b5efec9ca37c096)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b5efec9ca37c096)]
    fn rust_3b5efec9ca37c096(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b5efec9ca37c096"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b5efec9ca37c096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B5EFEC9CA37C096,
        GROUP_NAME,
        "count_rust_bmb_ereg_replace_t_3b5efec9ca37c096"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b5efec9ca37c096)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b5efec9ca37c096)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b5efec9ca37c096)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b5efec9ca37c096)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b5efec9ca37c096)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b5efec9ca37c096)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b5efec9ca37c096)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b5efec9ca37c096)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b5efec9ca37c096)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b5efec9ca37c096)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b5efec9ca37c096)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b5efec9ca37c096)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b5efec9ca37c096)]
    fn reference_3b5efec9ca37c096(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b5efec9ca37c096"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8909144d8ef04ae0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8909144D8EF04AE0,
        GROUP_NAME,
        "count_rust_bpreg_filter_t_0_8909144d8ef04ae0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8909144d8ef04ae0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8909144d8ef04ae0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8909144d8ef04ae0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8909144d8ef04ae0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8909144d8ef04ae0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8909144d8ef04ae0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8909144d8ef04ae0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8909144d8ef04ae0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8909144d8ef04ae0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8909144d8ef04ae0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8909144d8ef04ae0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8909144d8ef04ae0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8909144d8ef04ae0)]
    fn rust_8909144d8ef04ae0(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8909144d8ef04ae0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8909144d8ef04ae0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8909144D8EF04AE0,
        GROUP_NAME,
        "count_rust_bpreg_filter_t_0_8909144d8ef04ae0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8909144d8ef04ae0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8909144d8ef04ae0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8909144d8ef04ae0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8909144d8ef04ae0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8909144d8ef04ae0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8909144d8ef04ae0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8909144d8ef04ae0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8909144d8ef04ae0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8909144d8ef04ae0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8909144d8ef04ae0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8909144d8ef04ae0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8909144d8ef04ae0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8909144d8ef04ae0)]
    fn reference_8909144d8ef04ae0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8909144d8ef04ae0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb0595510075821b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB0595510075821B,
        GROUP_NAME,
        "count_rust_bmb_eregi_replace_t_fb0595510075821b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb0595510075821b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb0595510075821b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb0595510075821b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb0595510075821b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb0595510075821b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb0595510075821b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb0595510075821b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb0595510075821b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb0595510075821b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb0595510075821b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb0595510075821b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb0595510075821b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb0595510075821b)]
    fn rust_fb0595510075821b(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb0595510075821b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb0595510075821b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB0595510075821B,
        GROUP_NAME,
        "count_rust_bmb_eregi_replace_t_fb0595510075821b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb0595510075821b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb0595510075821b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb0595510075821b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb0595510075821b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb0595510075821b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb0595510075821b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb0595510075821b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb0595510075821b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb0595510075821b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb0595510075821b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb0595510075821b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb0595510075821b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb0595510075821b)]
    fn reference_fb0595510075821b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb0595510075821b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47ac4669bb506cd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47AC4669BB506CD3,
        GROUP_NAME,
        "count_rust_bshell_exec_t_0_47ac4669bb506cd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47ac4669bb506cd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47ac4669bb506cd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47ac4669bb506cd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47ac4669bb506cd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47ac4669bb506cd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47ac4669bb506cd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47ac4669bb506cd3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47ac4669bb506cd3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47ac4669bb506cd3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47ac4669bb506cd3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47ac4669bb506cd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47ac4669bb506cd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47ac4669bb506cd3)]
    fn rust_47ac4669bb506cd3(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47ac4669bb506cd3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47ac4669bb506cd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47AC4669BB506CD3,
        GROUP_NAME,
        "count_rust_bshell_exec_t_0_47ac4669bb506cd3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47ac4669bb506cd3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47ac4669bb506cd3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47ac4669bb506cd3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47ac4669bb506cd3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47ac4669bb506cd3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47ac4669bb506cd3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47ac4669bb506cd3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47ac4669bb506cd3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47ac4669bb506cd3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47ac4669bb506cd3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47ac4669bb506cd3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47ac4669bb506cd3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47ac4669bb506cd3)]
    fn reference_47ac4669bb506cd3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47ac4669bb506cd3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d83f906f02ef298(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D83F906F02EF298,
        GROUP_NAME,
        "count_rust_bsystem_t_0_500_5d83f906f02ef298"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d83f906f02ef298)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d83f906f02ef298)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d83f906f02ef298)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d83f906f02ef298)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d83f906f02ef298)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d83f906f02ef298)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d83f906f02ef298)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d83f906f02ef298)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d83f906f02ef298)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d83f906f02ef298)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d83f906f02ef298)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d83f906f02ef298)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d83f906f02ef298)]
    fn rust_5d83f906f02ef298(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d83f906f02ef298"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d83f906f02ef298(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D83F906F02EF298,
        GROUP_NAME,
        "count_rust_bsystem_t_0_500_5d83f906f02ef298"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d83f906f02ef298)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d83f906f02ef298)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d83f906f02ef298)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d83f906f02ef298)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d83f906f02ef298)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d83f906f02ef298)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d83f906f02ef298)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d83f906f02ef298)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d83f906f02ef298)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d83f906f02ef298)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d83f906f02ef298)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d83f906f02ef298)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d83f906f02ef298)]
    fn reference_5d83f906f02ef298(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d83f906f02ef298"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61aab3c7ac56714c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61AAB3C7AC56714C,
        GROUP_NAME,
        "count_rust_bexec_t_0_500_61aab3c7ac56714c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61aab3c7ac56714c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61aab3c7ac56714c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61aab3c7ac56714c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61aab3c7ac56714c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61aab3c7ac56714c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61aab3c7ac56714c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61aab3c7ac56714c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61aab3c7ac56714c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61aab3c7ac56714c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61aab3c7ac56714c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61aab3c7ac56714c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61aab3c7ac56714c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61aab3c7ac56714c)]
    fn rust_61aab3c7ac56714c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61aab3c7ac56714c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61aab3c7ac56714c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61AAB3C7AC56714C,
        GROUP_NAME,
        "count_rust_bexec_t_0_500_61aab3c7ac56714c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61aab3c7ac56714c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61aab3c7ac56714c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61aab3c7ac56714c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61aab3c7ac56714c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61aab3c7ac56714c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61aab3c7ac56714c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61aab3c7ac56714c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61aab3c7ac56714c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61aab3c7ac56714c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61aab3c7ac56714c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61aab3c7ac56714c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61aab3c7ac56714c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61aab3c7ac56714c)]
    fn reference_61aab3c7ac56714c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61aab3c7ac56714c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6cffa10127a5e8bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6CFFA10127A5E8BF,
        GROUP_NAME,
        "count_rust_bpopen_t_0_500_6cffa10127a5e8bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6cffa10127a5e8bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6cffa10127a5e8bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6cffa10127a5e8bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6cffa10127a5e8bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6cffa10127a5e8bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6cffa10127a5e8bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6cffa10127a5e8bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6cffa10127a5e8bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6cffa10127a5e8bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6cffa10127a5e8bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6cffa10127a5e8bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6cffa10127a5e8bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6cffa10127a5e8bf)]
    fn rust_6cffa10127a5e8bf(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6cffa10127a5e8bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6cffa10127a5e8bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CFFA10127A5E8BF,
        GROUP_NAME,
        "count_rust_bpopen_t_0_500_6cffa10127a5e8bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6cffa10127a5e8bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6cffa10127a5e8bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6cffa10127a5e8bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6cffa10127a5e8bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6cffa10127a5e8bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6cffa10127a5e8bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6cffa10127a5e8bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6cffa10127a5e8bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6cffa10127a5e8bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6cffa10127a5e8bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6cffa10127a5e8bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6cffa10127a5e8bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6cffa10127a5e8bf)]
    fn reference_6cffa10127a5e8bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6cffa10127a5e8bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_770b4e72e4c33c61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_770B4E72E4C33C61,
        GROUP_NAME,
        "count_rust_bpassthru_t_0_500_770b4e72e4c33c61"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_770b4e72e4c33c61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_770b4e72e4c33c61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_770b4e72e4c33c61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_770b4e72e4c33c61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_770b4e72e4c33c61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_770b4e72e4c33c61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_770b4e72e4c33c61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_770b4e72e4c33c61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_770b4e72e4c33c61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_770b4e72e4c33c61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_770b4e72e4c33c61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_770b4e72e4c33c61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_770b4e72e4c33c61)]
    fn rust_770b4e72e4c33c61(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_770b4e72e4c33c61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_770b4e72e4c33c61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_770B4E72E4C33C61,
        GROUP_NAME,
        "count_rust_bpassthru_t_0_500_770b4e72e4c33c61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_770b4e72e4c33c61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_770b4e72e4c33c61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_770b4e72e4c33c61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_770b4e72e4c33c61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_770b4e72e4c33c61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_770b4e72e4c33c61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_770b4e72e4c33c61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_770b4e72e4c33c61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_770b4e72e4c33c61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_770b4e72e4c33c61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_770b4e72e4c33c61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_770b4e72e4c33c61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_770b4e72e4c33c61)]
    fn reference_770b4e72e4c33c61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_770b4e72e4c33c61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81228bb741f451ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81228BB741F451EA,
        GROUP_NAME,
        "count_rust_bproc_open_t_0_81228bb741f451ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81228bb741f451ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81228bb741f451ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81228bb741f451ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81228bb741f451ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81228bb741f451ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81228bb741f451ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81228bb741f451ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81228bb741f451ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81228bb741f451ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81228bb741f451ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81228bb741f451ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81228bb741f451ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81228bb741f451ea)]
    fn rust_81228bb741f451ea(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81228bb741f451ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81228bb741f451ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81228BB741F451EA,
        GROUP_NAME,
        "count_rust_bproc_open_t_0_81228bb741f451ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81228bb741f451ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81228bb741f451ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81228bb741f451ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81228bb741f451ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81228bb741f451ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81228bb741f451ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81228bb741f451ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81228bb741f451ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81228bb741f451ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81228bb741f451ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81228bb741f451ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81228bb741f451ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81228bb741f451ea)]
    fn reference_81228bb741f451ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81228bb741f451ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99fb85b00c95236a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99FB85B00C95236A,
        GROUP_NAME,
        "count_rust_bcreate_function_t_0_99fb85b00c95236a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99fb85b00c95236a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99fb85b00c95236a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99fb85b00c95236a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99fb85b00c95236a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99fb85b00c95236a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99fb85b00c95236a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99fb85b00c95236a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99fb85b00c95236a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99fb85b00c95236a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99fb85b00c95236a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99fb85b00c95236a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99fb85b00c95236a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99fb85b00c95236a)]
    fn rust_99fb85b00c95236a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99fb85b00c95236a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99fb85b00c95236a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99FB85B00C95236A,
        GROUP_NAME,
        "count_rust_bcreate_function_t_0_99fb85b00c95236a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99fb85b00c95236a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99fb85b00c95236a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99fb85b00c95236a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99fb85b00c95236a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99fb85b00c95236a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99fb85b00c95236a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99fb85b00c95236a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99fb85b00c95236a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99fb85b00c95236a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99fb85b00c95236a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99fb85b00c95236a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99fb85b00c95236a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99fb85b00c95236a)]
    fn reference_99fb85b00c95236a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99fb85b00c95236a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a82149a22c13d1cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A82149A22C13D1CF,
        GROUP_NAME,
        "count_rust_bassert_t_0_500_a82149a22c13d1cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a82149a22c13d1cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a82149a22c13d1cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a82149a22c13d1cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a82149a22c13d1cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a82149a22c13d1cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a82149a22c13d1cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a82149a22c13d1cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a82149a22c13d1cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a82149a22c13d1cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a82149a22c13d1cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a82149a22c13d1cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a82149a22c13d1cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a82149a22c13d1cf)]
    fn rust_a82149a22c13d1cf(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a82149a22c13d1cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a82149a22c13d1cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A82149A22C13D1CF,
        GROUP_NAME,
        "count_rust_bassert_t_0_500_a82149a22c13d1cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a82149a22c13d1cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a82149a22c13d1cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a82149a22c13d1cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a82149a22c13d1cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a82149a22c13d1cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a82149a22c13d1cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a82149a22c13d1cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a82149a22c13d1cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a82149a22c13d1cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a82149a22c13d1cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a82149a22c13d1cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a82149a22c13d1cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a82149a22c13d1cf)]
    fn reference_a82149a22c13d1cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a82149a22c13d1cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0ebfc21506ce05d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0EBFC21506CE05D,
        GROUP_NAME,
        "count_rust_bassert_n_t_0_c0ebfc21506ce05d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0ebfc21506ce05d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0ebfc21506ce05d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0ebfc21506ce05d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0ebfc21506ce05d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0ebfc21506ce05d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0ebfc21506ce05d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0ebfc21506ce05d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0ebfc21506ce05d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0ebfc21506ce05d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0ebfc21506ce05d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0ebfc21506ce05d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0ebfc21506ce05d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0ebfc21506ce05d)]
    fn rust_c0ebfc21506ce05d(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0ebfc21506ce05d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0ebfc21506ce05d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0EBFC21506CE05D,
        GROUP_NAME,
        "count_rust_bassert_n_t_0_c0ebfc21506ce05d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0ebfc21506ce05d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0ebfc21506ce05d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0ebfc21506ce05d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0ebfc21506ce05d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0ebfc21506ce05d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0ebfc21506ce05d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0ebfc21506ce05d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0ebfc21506ce05d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0ebfc21506ce05d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0ebfc21506ce05d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0ebfc21506ce05d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0ebfc21506ce05d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0ebfc21506ce05d)]
    fn reference_c0ebfc21506ce05d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0ebfc21506ce05d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d862259dfade8b78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D862259DFADE8B78,
        GROUP_NAME,
        "count_rust_breflectionfunction_t_0_500_d862259dfade8b78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d862259dfade8b78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d862259dfade8b78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d862259dfade8b78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d862259dfade8b78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d862259dfade8b78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d862259dfade8b78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d862259dfade8b78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d862259dfade8b78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d862259dfade8b78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d862259dfade8b78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d862259dfade8b78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d862259dfade8b78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d862259dfade8b78)]
    fn rust_d862259dfade8b78(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d862259dfade8b78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d862259dfade8b78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D862259DFADE8B78,
        GROUP_NAME,
        "count_rust_breflectionfunction_t_0_500_d862259dfade8b78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d862259dfade8b78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d862259dfade8b78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d862259dfade8b78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d862259dfade8b78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d862259dfade8b78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d862259dfade8b78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d862259dfade8b78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d862259dfade8b78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d862259dfade8b78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d862259dfade8b78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d862259dfade8b78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d862259dfade8b78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d862259dfade8b78)]
    fn reference_d862259dfade8b78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d862259dfade8b78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e20c6726edab7c52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E20C6726EDAB7C52,
        GROUP_NAME,
        "count_rust_bpcntl_exec_t_0_e20c6726edab7c52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e20c6726edab7c52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e20c6726edab7c52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e20c6726edab7c52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e20c6726edab7c52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e20c6726edab7c52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e20c6726edab7c52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e20c6726edab7c52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e20c6726edab7c52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e20c6726edab7c52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e20c6726edab7c52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e20c6726edab7c52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e20c6726edab7c52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e20c6726edab7c52)]
    fn rust_e20c6726edab7c52(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e20c6726edab7c52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e20c6726edab7c52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E20C6726EDAB7C52,
        GROUP_NAME,
        "count_rust_bpcntl_exec_t_0_e20c6726edab7c52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e20c6726edab7c52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e20c6726edab7c52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e20c6726edab7c52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e20c6726edab7c52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e20c6726edab7c52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e20c6726edab7c52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e20c6726edab7c52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e20c6726edab7c52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e20c6726edab7c52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e20c6726edab7c52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e20c6726edab7c52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e20c6726edab7c52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e20c6726edab7c52)]
    fn reference_e20c6726edab7c52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e20c6726edab7c52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e88b4b92102c57d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E88B4B92102C57D3,
        GROUP_NAME,
        "count_rust_beval_t_0_500_e88b4b92102c57d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e88b4b92102c57d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e88b4b92102c57d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e88b4b92102c57d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e88b4b92102c57d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e88b4b92102c57d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e88b4b92102c57d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e88b4b92102c57d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e88b4b92102c57d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e88b4b92102c57d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e88b4b92102c57d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e88b4b92102c57d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e88b4b92102c57d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e88b4b92102c57d3)]
    fn rust_e88b4b92102c57d3(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e88b4b92102c57d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e88b4b92102c57d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E88B4B92102C57D3,
        GROUP_NAME,
        "count_rust_beval_t_0_500_e88b4b92102c57d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e88b4b92102c57d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e88b4b92102c57d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e88b4b92102c57d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e88b4b92102c57d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e88b4b92102c57d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e88b4b92102c57d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e88b4b92102c57d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e88b4b92102c57d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e88b4b92102c57d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e88b4b92102c57d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e88b4b92102c57d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e88b4b92102c57d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e88b4b92102c57d3)]
    fn reference_e88b4b92102c57d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e88b4b92102c57d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03e6e4c34f80873c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03E6E4C34F80873C,
        GROUP_NAME,
        "count_rust_beval_r_s_0_03e6e4c34f80873c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03e6e4c34f80873c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03e6e4c34f80873c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03e6e4c34f80873c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03e6e4c34f80873c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03e6e4c34f80873c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03e6e4c34f80873c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03e6e4c34f80873c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03e6e4c34f80873c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03e6e4c34f80873c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03e6e4c34f80873c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03e6e4c34f80873c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03e6e4c34f80873c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03e6e4c34f80873c)]
    fn rust_03e6e4c34f80873c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03e6e4c34f80873c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03e6e4c34f80873c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03E6E4C34F80873C,
        GROUP_NAME,
        "count_rust_beval_r_s_0_03e6e4c34f80873c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03e6e4c34f80873c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03e6e4c34f80873c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03e6e4c34f80873c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03e6e4c34f80873c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03e6e4c34f80873c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03e6e4c34f80873c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03e6e4c34f80873c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03e6e4c34f80873c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03e6e4c34f80873c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03e6e4c34f80873c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03e6e4c34f80873c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03e6e4c34f80873c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03e6e4c34f80873c)]
    fn reference_03e6e4c34f80873c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03e6e4c34f80873c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b0dd50b537bc3a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B0DD50B537BC3A4,
        GROUP_NAME,
        "count_rust_bexecute_s_4b0dd50b537bc3a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b0dd50b537bc3a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b0dd50b537bc3a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b0dd50b537bc3a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b0dd50b537bc3a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b0dd50b537bc3a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b0dd50b537bc3a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b0dd50b537bc3a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b0dd50b537bc3a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b0dd50b537bc3a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b0dd50b537bc3a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b0dd50b537bc3a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b0dd50b537bc3a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b0dd50b537bc3a4)]
    fn rust_4b0dd50b537bc3a4(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b0dd50b537bc3a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b0dd50b537bc3a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B0DD50B537BC3A4,
        GROUP_NAME,
        "count_rust_bexecute_s_4b0dd50b537bc3a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b0dd50b537bc3a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b0dd50b537bc3a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b0dd50b537bc3a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b0dd50b537bc3a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b0dd50b537bc3a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b0dd50b537bc3a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b0dd50b537bc3a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b0dd50b537bc3a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b0dd50b537bc3a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b0dd50b537bc3a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b0dd50b537bc3a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b0dd50b537bc3a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b0dd50b537bc3a4)]
    fn reference_4b0dd50b537bc3a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b0dd50b537bc3a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b436d40ea1886a43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B436D40EA1886A43,
        GROUP_NAME,
        "count_pcre_bsmartwatch_0_2_0_b436d40ea1886a43"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b436d40ea1886a43)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b436d40ea1886a43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b436d40ea1886a43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b436d40ea1886a43)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b436d40ea1886a43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b436d40ea1886a43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b436d40ea1886a43)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b436d40ea1886a43)]
    #[bench::space_run(args = (8usize), setup = setup_native_b436d40ea1886a43)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b436d40ea1886a43)]
    #[bench::alternating(args = (10usize), setup = setup_native_b436d40ea1886a43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b436d40ea1886a43)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b436d40ea1886a43)]
    fn native_b436d40ea1886a43(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b436d40ea1886a43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b436d40ea1886a43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B436D40EA1886A43,
        GROUP_NAME,
        "count_rust_bsmartwatch_0_2_0_b436d40ea1886a43"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b436d40ea1886a43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b436d40ea1886a43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b436d40ea1886a43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b436d40ea1886a43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b436d40ea1886a43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b436d40ea1886a43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b436d40ea1886a43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b436d40ea1886a43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b436d40ea1886a43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b436d40ea1886a43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b436d40ea1886a43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b436d40ea1886a43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b436d40ea1886a43)]
    fn rust_b436d40ea1886a43(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b436d40ea1886a43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b436d40ea1886a43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B436D40EA1886A43,
        GROUP_NAME,
        "count_rust_bsmartwatch_0_2_0_b436d40ea1886a43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b436d40ea1886a43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b436d40ea1886a43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b436d40ea1886a43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b436d40ea1886a43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b436d40ea1886a43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b436d40ea1886a43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b436d40ea1886a43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b436d40ea1886a43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b436d40ea1886a43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b436d40ea1886a43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b436d40ea1886a43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b436d40ea1886a43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b436d40ea1886a43)]
    fn reference_b436d40ea1886a43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b436d40ea1886a43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6d6c1995589cd0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6D6C1995589CD0E,
        GROUP_NAME,
        "count_rust_i_data_b_f6d6c1995589cd0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6d6c1995589cd0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6d6c1995589cd0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6d6c1995589cd0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6d6c1995589cd0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6d6c1995589cd0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6d6c1995589cd0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6d6c1995589cd0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6d6c1995589cd0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6d6c1995589cd0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6d6c1995589cd0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6d6c1995589cd0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6d6c1995589cd0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6d6c1995589cd0e)]
    fn rust_f6d6c1995589cd0e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6d6c1995589cd0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6d6c1995589cd0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6D6C1995589CD0E,
        GROUP_NAME,
        "count_rust_i_data_b_f6d6c1995589cd0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6d6c1995589cd0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6d6c1995589cd0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6d6c1995589cd0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6d6c1995589cd0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6d6c1995589cd0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6d6c1995589cd0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6d6c1995589cd0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6d6c1995589cd0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6d6c1995589cd0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6d6c1995589cd0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6d6c1995589cd0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6d6c1995589cd0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6d6c1995589cd0e)]
    fn reference_f6d6c1995589cd0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6d6c1995589cd0e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce1072484839cff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_CE1072484839CFF2, GROUP_NAME, "count_pcre_d_d_ce1072484839cff2")]
    #[bench::empty(args = (0usize), setup = setup_native_ce1072484839cff2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce1072484839cff2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce1072484839cff2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce1072484839cff2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce1072484839cff2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce1072484839cff2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce1072484839cff2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce1072484839cff2)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce1072484839cff2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce1072484839cff2)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce1072484839cff2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce1072484839cff2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce1072484839cff2)]
    fn native_ce1072484839cff2(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce1072484839cff2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce1072484839cff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CE1072484839CFF2, GROUP_NAME, "count_rust_d_d_ce1072484839cff2")]
    #[bench::empty(args = (0usize), setup = setup_rust_ce1072484839cff2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce1072484839cff2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce1072484839cff2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce1072484839cff2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce1072484839cff2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce1072484839cff2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce1072484839cff2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce1072484839cff2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce1072484839cff2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce1072484839cff2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce1072484839cff2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce1072484839cff2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce1072484839cff2)]
    fn rust_ce1072484839cff2(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce1072484839cff2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce1072484839cff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE1072484839CFF2,
        GROUP_NAME,
        "count_rust_d_d_ce1072484839cff2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce1072484839cff2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce1072484839cff2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce1072484839cff2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce1072484839cff2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce1072484839cff2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce1072484839cff2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce1072484839cff2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce1072484839cff2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce1072484839cff2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce1072484839cff2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce1072484839cff2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce1072484839cff2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce1072484839cff2)]
    fn reference_ce1072484839cff2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce1072484839cff2"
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
                criterion::BenchmarkId::new(RUST_82798C2C56C7445E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82798c2c56c7445e(regime);
                    bencher.iter(|| rust_82798c2c56c7445e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82798C2C56C7445E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82798c2c56c7445e(regime);
                    bencher.iter(|| reference_82798c2c56c7445e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A4839A7B9279D97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a4839a7b9279d97(regime);
                    bencher.iter(|| rust_4a4839a7b9279d97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A4839A7B9279D97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a4839a7b9279d97(regime);
                    bencher.iter(|| reference_4a4839a7b9279d97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_412D8D0DBC8A49D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_412d8d0dbc8a49d9(regime);
                    bencher.iter(|| rust_412d8d0dbc8a49d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_412D8D0DBC8A49D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_412d8d0dbc8a49d9(regime);
                    bencher.iter(|| reference_412d8d0dbc8a49d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AD5926BF7CEB4D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ad5926bf7ceb4d2(regime);
                    bencher.iter(|| rust_5ad5926bf7ceb4d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AD5926BF7CEB4D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ad5926bf7ceb4d2(regime);
                    bencher.iter(|| reference_5ad5926bf7ceb4d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_954DC71D75D8FFEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_954dc71d75d8ffee(regime);
                    bencher.iter(|| rust_954dc71d75d8ffee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_954DC71D75D8FFEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_954dc71d75d8ffee(regime);
                    bencher.iter(|| reference_954dc71d75d8ffee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A74E24EAA09811E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a74e24eaa09811e5(regime);
                    bencher.iter(|| rust_a74e24eaa09811e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A74E24EAA09811E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a74e24eaa09811e5(regime);
                    bencher.iter(|| reference_a74e24eaa09811e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4184857B902E4C9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4184857b902e4c9f(regime);
                    bencher.iter(|| rust_4184857b902e4c9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4184857B902E4C9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4184857b902e4c9f(regime);
                    bencher.iter(|| reference_4184857b902e4c9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C6C203BFCDA7AB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c6c203bfcda7ab6(regime);
                    bencher.iter(|| rust_6c6c203bfcda7ab6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C6C203BFCDA7AB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c6c203bfcda7ab6(regime);
                    bencher.iter(|| reference_6c6c203bfcda7ab6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D0C363C55773F52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d0c363c55773f52(regime);
                    bencher.iter(|| rust_8d0c363c55773f52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D0C363C55773F52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d0c363c55773f52(regime);
                    bencher.iter(|| reference_8d0c363c55773f52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10EB7589EF1974F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10eb7589ef1974f2(regime);
                    bencher.iter(|| rust_10eb7589ef1974f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10EB7589EF1974F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10eb7589ef1974f2(regime);
                    bencher.iter(|| reference_10eb7589ef1974f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_343B8108313873C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_343b8108313873c9(regime);
                    bencher.iter(|| rust_343b8108313873c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_343B8108313873C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_343b8108313873c9(regime);
                    bencher.iter(|| reference_343b8108313873c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_112D1EE47954BAA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_112d1ee47954baa6(regime);
                    bencher.iter(|| rust_112d1ee47954baa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_112D1EE47954BAA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_112d1ee47954baa6(regime);
                    bencher.iter(|| reference_112d1ee47954baa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B5EFEC9CA37C096.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b5efec9ca37c096(regime);
                    bencher.iter(|| rust_3b5efec9ca37c096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B5EFEC9CA37C096.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b5efec9ca37c096(regime);
                    bencher.iter(|| reference_3b5efec9ca37c096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8909144D8EF04AE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8909144d8ef04ae0(regime);
                    bencher.iter(|| rust_8909144d8ef04ae0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8909144D8EF04AE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8909144d8ef04ae0(regime);
                    bencher.iter(|| reference_8909144d8ef04ae0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB0595510075821B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb0595510075821b(regime);
                    bencher.iter(|| rust_fb0595510075821b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB0595510075821B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb0595510075821b(regime);
                    bencher.iter(|| reference_fb0595510075821b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47AC4669BB506CD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47ac4669bb506cd3(regime);
                    bencher.iter(|| rust_47ac4669bb506cd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47AC4669BB506CD3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47ac4669bb506cd3(regime);
                    bencher.iter(|| reference_47ac4669bb506cd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D83F906F02EF298.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d83f906f02ef298(regime);
                    bencher.iter(|| rust_5d83f906f02ef298(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D83F906F02EF298.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d83f906f02ef298(regime);
                    bencher.iter(|| reference_5d83f906f02ef298(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61AAB3C7AC56714C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61aab3c7ac56714c(regime);
                    bencher.iter(|| rust_61aab3c7ac56714c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61AAB3C7AC56714C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61aab3c7ac56714c(regime);
                    bencher.iter(|| reference_61aab3c7ac56714c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CFFA10127A5E8BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6cffa10127a5e8bf(regime);
                    bencher.iter(|| rust_6cffa10127a5e8bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CFFA10127A5E8BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6cffa10127a5e8bf(regime);
                    bencher.iter(|| reference_6cffa10127a5e8bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_770B4E72E4C33C61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_770b4e72e4c33c61(regime);
                    bencher.iter(|| rust_770b4e72e4c33c61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_770B4E72E4C33C61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_770b4e72e4c33c61(regime);
                    bencher.iter(|| reference_770b4e72e4c33c61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81228BB741F451EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81228bb741f451ea(regime);
                    bencher.iter(|| rust_81228bb741f451ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81228BB741F451EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81228bb741f451ea(regime);
                    bencher.iter(|| reference_81228bb741f451ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99FB85B00C95236A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99fb85b00c95236a(regime);
                    bencher.iter(|| rust_99fb85b00c95236a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99FB85B00C95236A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99fb85b00c95236a(regime);
                    bencher.iter(|| reference_99fb85b00c95236a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A82149A22C13D1CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a82149a22c13d1cf(regime);
                    bencher.iter(|| rust_a82149a22c13d1cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A82149A22C13D1CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a82149a22c13d1cf(regime);
                    bencher.iter(|| reference_a82149a22c13d1cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0EBFC21506CE05D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0ebfc21506ce05d(regime);
                    bencher.iter(|| rust_c0ebfc21506ce05d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0EBFC21506CE05D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0ebfc21506ce05d(regime);
                    bencher.iter(|| reference_c0ebfc21506ce05d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D862259DFADE8B78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d862259dfade8b78(regime);
                    bencher.iter(|| rust_d862259dfade8b78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D862259DFADE8B78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d862259dfade8b78(regime);
                    bencher.iter(|| reference_d862259dfade8b78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E20C6726EDAB7C52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e20c6726edab7c52(regime);
                    bencher.iter(|| rust_e20c6726edab7c52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E20C6726EDAB7C52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e20c6726edab7c52(regime);
                    bencher.iter(|| reference_e20c6726edab7c52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E88B4B92102C57D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e88b4b92102c57d3(regime);
                    bencher.iter(|| rust_e88b4b92102c57d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E88B4B92102C57D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e88b4b92102c57d3(regime);
                    bencher.iter(|| reference_e88b4b92102c57d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03E6E4C34F80873C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03e6e4c34f80873c(regime);
                    bencher.iter(|| rust_03e6e4c34f80873c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03E6E4C34F80873C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03e6e4c34f80873c(regime);
                    bencher.iter(|| reference_03e6e4c34f80873c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B0DD50B537BC3A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b0dd50b537bc3a4(regime);
                    bencher.iter(|| rust_4b0dd50b537bc3a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B0DD50B537BC3A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b0dd50b537bc3a4(regime);
                    bencher.iter(|| reference_4b0dd50b537bc3a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B436D40EA1886A43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b436d40ea1886a43(regime);
                    bencher.iter(|| native_b436d40ea1886a43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B436D40EA1886A43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b436d40ea1886a43(regime);
                    bencher.iter(|| rust_b436d40ea1886a43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B436D40EA1886A43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b436d40ea1886a43(regime);
                    bencher.iter(|| reference_b436d40ea1886a43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6D6C1995589CD0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6d6c1995589cd0e(regime);
                    bencher.iter(|| rust_f6d6c1995589cd0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6D6C1995589CD0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6d6c1995589cd0e(regime);
                    bencher.iter(|| reference_f6d6c1995589cd0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE1072484839CFF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce1072484839cff2(regime);
                    bencher.iter(|| native_ce1072484839cff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE1072484839CFF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce1072484839cff2(regime);
                    bencher.iter(|| rust_ce1072484839cff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE1072484839CFF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce1072484839cff2(regime);
                    bencher.iter(|| reference_ce1072484839cff2(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_82798C2C56C7445E , REFERENCE_82798C2C56C7445E , RUST_4A4839A7B9279D97 , REFERENCE_4A4839A7B9279D97 , RUST_412D8D0DBC8A49D9 , REFERENCE_412D8D0DBC8A49D9 , RUST_5AD5926BF7CEB4D2 , REFERENCE_5AD5926BF7CEB4D2 , RUST_954DC71D75D8FFEE , REFERENCE_954DC71D75D8FFEE , RUST_A74E24EAA09811E5 , REFERENCE_A74E24EAA09811E5 , RUST_4184857B902E4C9F , REFERENCE_4184857B902E4C9F , RUST_6C6C203BFCDA7AB6 , REFERENCE_6C6C203BFCDA7AB6 , RUST_8D0C363C55773F52 , REFERENCE_8D0C363C55773F52 , RUST_10EB7589EF1974F2 , REFERENCE_10EB7589EF1974F2 , RUST_343B8108313873C9 , REFERENCE_343B8108313873C9 , RUST_112D1EE47954BAA6 , REFERENCE_112D1EE47954BAA6 , RUST_3B5EFEC9CA37C096 , REFERENCE_3B5EFEC9CA37C096 , RUST_8909144D8EF04AE0 , REFERENCE_8909144D8EF04AE0 , RUST_FB0595510075821B , REFERENCE_FB0595510075821B , RUST_47AC4669BB506CD3 , REFERENCE_47AC4669BB506CD3 , RUST_5D83F906F02EF298 , REFERENCE_5D83F906F02EF298 , RUST_61AAB3C7AC56714C , REFERENCE_61AAB3C7AC56714C , RUST_6CFFA10127A5E8BF , REFERENCE_6CFFA10127A5E8BF , RUST_770B4E72E4C33C61 , REFERENCE_770B4E72E4C33C61 , RUST_81228BB741F451EA , REFERENCE_81228BB741F451EA , RUST_99FB85B00C95236A , REFERENCE_99FB85B00C95236A , RUST_A82149A22C13D1CF , REFERENCE_A82149A22C13D1CF , RUST_C0EBFC21506CE05D , REFERENCE_C0EBFC21506CE05D , RUST_D862259DFADE8B78 , REFERENCE_D862259DFADE8B78 , RUST_E20C6726EDAB7C52 , REFERENCE_E20C6726EDAB7C52 , RUST_E88B4B92102C57D3 , REFERENCE_E88B4B92102C57D3 , RUST_03E6E4C34F80873C , REFERENCE_03E6E4C34F80873C , RUST_4B0DD50B537BC3A4 , REFERENCE_4B0DD50B537BC3A4 , NATIVE_B436D40EA1886A43 , RUST_B436D40EA1886A43 , REFERENCE_B436D40EA1886A43 , RUST_F6D6C1995589CD0E , REFERENCE_F6D6C1995589CD0E , NATIVE_CE1072484839CFF2 , RUST_CE1072484839CFF2 , REFERENCE_CE1072484839CFF2] , } , } ,);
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
