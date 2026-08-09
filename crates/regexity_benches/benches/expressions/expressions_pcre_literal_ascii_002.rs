//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_literal_ascii_002";
regexity::regex!(Native0, "Win16", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "Win16", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "Win32", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "Win32", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\/scomma office2007\\.cab", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\/scomma office2007\\.cab", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\[The system is already monitored\\]",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\[The system is already monitored\\]",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\/JBIG2Decode", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\/JBIG2Decode", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "Quest", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "Quest", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "BMP;", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "BMP;", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\/ASCIIHexDecode", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\/ASCIIHexDecode", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "Outlook-Express\\/7\\.0", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "Outlook-Express\\/7\\.0", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\[%19s\\] %25s\\:    %s", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\[%19s\\] %25s\\:    %s", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\- Browser activity \\(FF\\)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\- Browser activity \\(FF\\)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\/URL ", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\/URL ", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\.write", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\.write", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\$\\(mms\\$target\\)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\$\\(mms\\$target\\)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "IconFile=script:", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "IconFile=script:", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "Quest 3", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "Quest 3", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "Quest 2", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "Quest 2", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\/scomma kbd101\\.sys", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\/scomma kbd101\\.sys", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
static ENTRIES: [support::Entry; 18usize] = [
    support::Entry {
        local: 0usize,
        index: 5244usize,
        id: "be8212f49cc5b18a",
        pattern: "Win16",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 5245usize,
        id: "be8916f49ccbd704",
        pattern: "Win32",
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
        index: 6899usize,
        id: "beb78bf70a41229d",
        pattern: "\\/scomma office2007\\.cab",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 7397usize,
        id: "c1ca9b948bad2340",
        pattern: "\\[The system is already monitored\\]",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 6828usize,
        id: "c57e210ebba6c3c4",
        pattern: "\\/JBIG2Decode",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 5097usize,
        id: "c74e8775f65e90dd",
        pattern: "Quest",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4654usize,
        id: "cf112ca71f796df9",
        pattern: "BMP;",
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
        index: 6817usize,
        id: "d663a6f5a0137c7a",
        pattern: "\\/ASCIIHexDecode",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 5043usize,
        id: "e055b889af382fc1",
        pattern: "Outlook-Express\\/7\\.0",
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
        index: 7317usize,
        id: "e1e3845ae93782fe",
        pattern: "\\[%19s\\] %25s\\:    %s",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 6585usize,
        id: "e3e0cc68f410683e",
        pattern: "\\- Browser activity \\(FF\\)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 6840usize,
        id: "e60b0821903371ef",
        pattern: "\\/URL ",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 6787usize,
        id: "ec5f408756f10ff2",
        pattern: "\\.write",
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
        index: 6294usize,
        id: "f1a06222c6a6a40a",
        pattern: "\\$\\(mms\\$target\\)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/vms/mms2make.pl",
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
        index: 4908usize,
        id: "f23765879e51713c",
        pattern: "IconFile=script:",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_url_persitence.yar",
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
        index: 5099usize,
        id: "fd58f31771af6f3c",
        pattern: "Quest 3",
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
        index: 5098usize,
        id: "fd58f41771af70ef",
        pattern: "Quest 2",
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
        index: 6898usize,
        id: "ff459e1a1d7ef4ec",
        pattern: "\\/scomma kbd101\\.sys",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
];
mod measurements {
    use super::*;
    fn setup_rust_be8212f49cc5b18a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BE8212F49CC5B18A, GROUP_NAME, "count_rust_win16_be8212f49cc5b18a")]
    #[bench::empty(args = (0usize), setup = setup_rust_be8212f49cc5b18a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be8212f49cc5b18a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be8212f49cc5b18a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be8212f49cc5b18a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be8212f49cc5b18a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be8212f49cc5b18a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be8212f49cc5b18a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be8212f49cc5b18a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be8212f49cc5b18a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be8212f49cc5b18a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be8212f49cc5b18a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be8212f49cc5b18a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be8212f49cc5b18a)]
    fn rust_be8212f49cc5b18a(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be8212f49cc5b18a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be8212f49cc5b18a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE8212F49CC5B18A,
        GROUP_NAME,
        "count_rust_win16_be8212f49cc5b18a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be8212f49cc5b18a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be8212f49cc5b18a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be8212f49cc5b18a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be8212f49cc5b18a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be8212f49cc5b18a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be8212f49cc5b18a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be8212f49cc5b18a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be8212f49cc5b18a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be8212f49cc5b18a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be8212f49cc5b18a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be8212f49cc5b18a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be8212f49cc5b18a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be8212f49cc5b18a)]
    fn reference_be8212f49cc5b18a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be8212f49cc5b18a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be8916f49ccbd704(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BE8916F49CCBD704, GROUP_NAME, "count_rust_win32_be8916f49ccbd704")]
    #[bench::empty(args = (0usize), setup = setup_rust_be8916f49ccbd704)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be8916f49ccbd704)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be8916f49ccbd704)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be8916f49ccbd704)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be8916f49ccbd704)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be8916f49ccbd704)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be8916f49ccbd704)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be8916f49ccbd704)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be8916f49ccbd704)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be8916f49ccbd704)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be8916f49ccbd704)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be8916f49ccbd704)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be8916f49ccbd704)]
    fn rust_be8916f49ccbd704(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be8916f49ccbd704"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be8916f49ccbd704(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE8916F49CCBD704,
        GROUP_NAME,
        "count_rust_win32_be8916f49ccbd704"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be8916f49ccbd704)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be8916f49ccbd704)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be8916f49ccbd704)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be8916f49ccbd704)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be8916f49ccbd704)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be8916f49ccbd704)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be8916f49ccbd704)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be8916f49ccbd704)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be8916f49ccbd704)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be8916f49ccbd704)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be8916f49ccbd704)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be8916f49ccbd704)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be8916f49ccbd704)]
    fn reference_be8916f49ccbd704(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be8916f49ccbd704"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_beb78bf70a41229d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEB78BF70A41229D,
        GROUP_NAME,
        "count_rust_scomma_office2007_cab_beb78bf70a41229d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_beb78bf70a41229d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_beb78bf70a41229d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_beb78bf70a41229d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_beb78bf70a41229d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_beb78bf70a41229d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_beb78bf70a41229d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_beb78bf70a41229d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_beb78bf70a41229d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_beb78bf70a41229d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_beb78bf70a41229d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_beb78bf70a41229d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_beb78bf70a41229d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_beb78bf70a41229d)]
    fn rust_beb78bf70a41229d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_beb78bf70a41229d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_beb78bf70a41229d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEB78BF70A41229D,
        GROUP_NAME,
        "count_rust_scomma_office2007_cab_beb78bf70a41229d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_beb78bf70a41229d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_beb78bf70a41229d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_beb78bf70a41229d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_beb78bf70a41229d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_beb78bf70a41229d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_beb78bf70a41229d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_beb78bf70a41229d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_beb78bf70a41229d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_beb78bf70a41229d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_beb78bf70a41229d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_beb78bf70a41229d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_beb78bf70a41229d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_beb78bf70a41229d)]
    fn reference_beb78bf70a41229d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_beb78bf70a41229d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1ca9b948bad2340(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1CA9B948BAD2340,
        GROUP_NAME,
        "count_rust_the_system_is_already_c1ca9b948bad2340"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1ca9b948bad2340)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1ca9b948bad2340)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1ca9b948bad2340)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1ca9b948bad2340)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1ca9b948bad2340)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1ca9b948bad2340)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1ca9b948bad2340)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1ca9b948bad2340)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1ca9b948bad2340)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1ca9b948bad2340)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1ca9b948bad2340)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1ca9b948bad2340)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1ca9b948bad2340)]
    fn rust_c1ca9b948bad2340(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1ca9b948bad2340"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1ca9b948bad2340(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1CA9B948BAD2340,
        GROUP_NAME,
        "count_rust_the_system_is_already_c1ca9b948bad2340"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1ca9b948bad2340)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1ca9b948bad2340)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1ca9b948bad2340)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1ca9b948bad2340)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1ca9b948bad2340)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1ca9b948bad2340)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1ca9b948bad2340)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1ca9b948bad2340)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1ca9b948bad2340)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1ca9b948bad2340)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1ca9b948bad2340)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1ca9b948bad2340)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1ca9b948bad2340)]
    fn reference_c1ca9b948bad2340(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1ca9b948bad2340"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c57e210ebba6c3c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C57E210EBBA6C3C4,
        GROUP_NAME,
        "count_rust_jbig2decode_c57e210ebba6c3c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c57e210ebba6c3c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c57e210ebba6c3c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c57e210ebba6c3c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c57e210ebba6c3c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c57e210ebba6c3c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c57e210ebba6c3c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c57e210ebba6c3c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c57e210ebba6c3c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c57e210ebba6c3c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c57e210ebba6c3c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c57e210ebba6c3c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c57e210ebba6c3c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c57e210ebba6c3c4)]
    fn rust_c57e210ebba6c3c4(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c57e210ebba6c3c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c57e210ebba6c3c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C57E210EBBA6C3C4,
        GROUP_NAME,
        "count_rust_jbig2decode_c57e210ebba6c3c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c57e210ebba6c3c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c57e210ebba6c3c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c57e210ebba6c3c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c57e210ebba6c3c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c57e210ebba6c3c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c57e210ebba6c3c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c57e210ebba6c3c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c57e210ebba6c3c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c57e210ebba6c3c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c57e210ebba6c3c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c57e210ebba6c3c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c57e210ebba6c3c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c57e210ebba6c3c4)]
    fn reference_c57e210ebba6c3c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c57e210ebba6c3c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c74e8775f65e90dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C74E8775F65E90DD, GROUP_NAME, "count_rust_quest_c74e8775f65e90dd")]
    #[bench::empty(args = (0usize), setup = setup_rust_c74e8775f65e90dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c74e8775f65e90dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c74e8775f65e90dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c74e8775f65e90dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c74e8775f65e90dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c74e8775f65e90dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c74e8775f65e90dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c74e8775f65e90dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c74e8775f65e90dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c74e8775f65e90dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c74e8775f65e90dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c74e8775f65e90dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c74e8775f65e90dd)]
    fn rust_c74e8775f65e90dd(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c74e8775f65e90dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c74e8775f65e90dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C74E8775F65E90DD,
        GROUP_NAME,
        "count_rust_quest_c74e8775f65e90dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c74e8775f65e90dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c74e8775f65e90dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c74e8775f65e90dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c74e8775f65e90dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c74e8775f65e90dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c74e8775f65e90dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c74e8775f65e90dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c74e8775f65e90dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c74e8775f65e90dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c74e8775f65e90dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c74e8775f65e90dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c74e8775f65e90dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c74e8775f65e90dd)]
    fn reference_c74e8775f65e90dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c74e8775f65e90dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf112ca71f796df9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CF112CA71F796DF9, GROUP_NAME, "count_rust_bmp_cf112ca71f796df9")]
    #[bench::empty(args = (0usize), setup = setup_rust_cf112ca71f796df9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf112ca71f796df9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf112ca71f796df9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf112ca71f796df9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf112ca71f796df9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf112ca71f796df9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf112ca71f796df9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf112ca71f796df9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf112ca71f796df9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf112ca71f796df9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf112ca71f796df9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf112ca71f796df9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf112ca71f796df9)]
    fn rust_cf112ca71f796df9(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf112ca71f796df9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf112ca71f796df9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF112CA71F796DF9,
        GROUP_NAME,
        "count_rust_bmp_cf112ca71f796df9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf112ca71f796df9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf112ca71f796df9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf112ca71f796df9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf112ca71f796df9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf112ca71f796df9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf112ca71f796df9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf112ca71f796df9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf112ca71f796df9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf112ca71f796df9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf112ca71f796df9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf112ca71f796df9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf112ca71f796df9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf112ca71f796df9)]
    fn reference_cf112ca71f796df9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf112ca71f796df9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d663a6f5a0137c7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D663A6F5A0137C7A,
        GROUP_NAME,
        "count_rust_asciihexdecode_d663a6f5a0137c7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d663a6f5a0137c7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d663a6f5a0137c7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d663a6f5a0137c7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d663a6f5a0137c7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d663a6f5a0137c7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d663a6f5a0137c7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d663a6f5a0137c7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d663a6f5a0137c7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d663a6f5a0137c7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d663a6f5a0137c7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d663a6f5a0137c7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d663a6f5a0137c7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d663a6f5a0137c7a)]
    fn rust_d663a6f5a0137c7a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d663a6f5a0137c7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d663a6f5a0137c7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D663A6F5A0137C7A,
        GROUP_NAME,
        "count_rust_asciihexdecode_d663a6f5a0137c7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d663a6f5a0137c7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d663a6f5a0137c7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d663a6f5a0137c7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d663a6f5a0137c7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d663a6f5a0137c7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d663a6f5a0137c7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d663a6f5a0137c7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d663a6f5a0137c7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d663a6f5a0137c7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d663a6f5a0137c7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d663a6f5a0137c7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d663a6f5a0137c7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d663a6f5a0137c7a)]
    fn reference_d663a6f5a0137c7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d663a6f5a0137c7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e055b889af382fc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E055B889AF382FC1,
        GROUP_NAME,
        "count_rust_outlook_express_7_0_e055b889af382fc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e055b889af382fc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e055b889af382fc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e055b889af382fc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e055b889af382fc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e055b889af382fc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e055b889af382fc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e055b889af382fc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e055b889af382fc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e055b889af382fc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e055b889af382fc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e055b889af382fc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e055b889af382fc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e055b889af382fc1)]
    fn rust_e055b889af382fc1(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e055b889af382fc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e055b889af382fc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E055B889AF382FC1,
        GROUP_NAME,
        "count_rust_outlook_express_7_0_e055b889af382fc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e055b889af382fc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e055b889af382fc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e055b889af382fc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e055b889af382fc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e055b889af382fc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e055b889af382fc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e055b889af382fc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e055b889af382fc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e055b889af382fc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e055b889af382fc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e055b889af382fc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e055b889af382fc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e055b889af382fc1)]
    fn reference_e055b889af382fc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e055b889af382fc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1e3845ae93782fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1E3845AE93782FE,
        GROUP_NAME,
        "count_rust_19s_25s_s_e1e3845ae93782fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1e3845ae93782fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1e3845ae93782fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1e3845ae93782fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1e3845ae93782fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1e3845ae93782fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1e3845ae93782fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1e3845ae93782fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1e3845ae93782fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1e3845ae93782fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1e3845ae93782fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1e3845ae93782fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1e3845ae93782fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1e3845ae93782fe)]
    fn rust_e1e3845ae93782fe(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1e3845ae93782fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1e3845ae93782fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1E3845AE93782FE,
        GROUP_NAME,
        "count_rust_19s_25s_s_e1e3845ae93782fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1e3845ae93782fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1e3845ae93782fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1e3845ae93782fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1e3845ae93782fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1e3845ae93782fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1e3845ae93782fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1e3845ae93782fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1e3845ae93782fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1e3845ae93782fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1e3845ae93782fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1e3845ae93782fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1e3845ae93782fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1e3845ae93782fe)]
    fn reference_e1e3845ae93782fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1e3845ae93782fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3e0cc68f410683e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3E0CC68F410683E,
        GROUP_NAME,
        "count_rust_browser_activity_ff_e3e0cc68f410683e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3e0cc68f410683e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3e0cc68f410683e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3e0cc68f410683e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3e0cc68f410683e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3e0cc68f410683e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3e0cc68f410683e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3e0cc68f410683e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3e0cc68f410683e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3e0cc68f410683e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3e0cc68f410683e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3e0cc68f410683e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3e0cc68f410683e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3e0cc68f410683e)]
    fn rust_e3e0cc68f410683e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3e0cc68f410683e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3e0cc68f410683e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3E0CC68F410683E,
        GROUP_NAME,
        "count_rust_browser_activity_ff_e3e0cc68f410683e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3e0cc68f410683e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3e0cc68f410683e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3e0cc68f410683e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3e0cc68f410683e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3e0cc68f410683e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3e0cc68f410683e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3e0cc68f410683e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3e0cc68f410683e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3e0cc68f410683e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3e0cc68f410683e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3e0cc68f410683e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3e0cc68f410683e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3e0cc68f410683e)]
    fn reference_e3e0cc68f410683e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3e0cc68f410683e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e60b0821903371ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E60B0821903371EF, GROUP_NAME, "count_rust_url_e60b0821903371ef")]
    #[bench::empty(args = (0usize), setup = setup_rust_e60b0821903371ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e60b0821903371ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e60b0821903371ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e60b0821903371ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e60b0821903371ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e60b0821903371ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e60b0821903371ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e60b0821903371ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e60b0821903371ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e60b0821903371ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e60b0821903371ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e60b0821903371ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e60b0821903371ef)]
    fn rust_e60b0821903371ef(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e60b0821903371ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e60b0821903371ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E60B0821903371EF,
        GROUP_NAME,
        "count_rust_url_e60b0821903371ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e60b0821903371ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e60b0821903371ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e60b0821903371ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e60b0821903371ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e60b0821903371ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e60b0821903371ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e60b0821903371ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e60b0821903371ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e60b0821903371ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e60b0821903371ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e60b0821903371ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e60b0821903371ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e60b0821903371ef)]
    fn reference_e60b0821903371ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e60b0821903371ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec5f408756f10ff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EC5F408756F10FF2, GROUP_NAME, "count_rust_write_ec5f408756f10ff2")]
    #[bench::empty(args = (0usize), setup = setup_rust_ec5f408756f10ff2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec5f408756f10ff2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec5f408756f10ff2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec5f408756f10ff2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec5f408756f10ff2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec5f408756f10ff2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec5f408756f10ff2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec5f408756f10ff2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec5f408756f10ff2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec5f408756f10ff2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec5f408756f10ff2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec5f408756f10ff2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec5f408756f10ff2)]
    fn rust_ec5f408756f10ff2(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec5f408756f10ff2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec5f408756f10ff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC5F408756F10FF2,
        GROUP_NAME,
        "count_rust_write_ec5f408756f10ff2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec5f408756f10ff2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec5f408756f10ff2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec5f408756f10ff2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec5f408756f10ff2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec5f408756f10ff2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec5f408756f10ff2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec5f408756f10ff2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec5f408756f10ff2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec5f408756f10ff2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec5f408756f10ff2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec5f408756f10ff2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec5f408756f10ff2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec5f408756f10ff2)]
    fn reference_ec5f408756f10ff2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec5f408756f10ff2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1a06222c6a6a40a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1A06222C6A6A40A,
        GROUP_NAME,
        "count_rust_mms_target_f1a06222c6a6a40a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1a06222c6a6a40a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1a06222c6a6a40a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1a06222c6a6a40a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1a06222c6a6a40a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1a06222c6a6a40a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1a06222c6a6a40a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1a06222c6a6a40a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1a06222c6a6a40a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1a06222c6a6a40a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1a06222c6a6a40a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1a06222c6a6a40a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1a06222c6a6a40a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1a06222c6a6a40a)]
    fn rust_f1a06222c6a6a40a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1a06222c6a6a40a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1a06222c6a6a40a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1A06222C6A6A40A,
        GROUP_NAME,
        "count_rust_mms_target_f1a06222c6a6a40a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1a06222c6a6a40a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1a06222c6a6a40a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1a06222c6a6a40a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1a06222c6a6a40a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1a06222c6a6a40a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1a06222c6a6a40a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1a06222c6a6a40a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1a06222c6a6a40a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1a06222c6a6a40a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1a06222c6a6a40a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1a06222c6a6a40a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1a06222c6a6a40a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1a06222c6a6a40a)]
    fn reference_f1a06222c6a6a40a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1a06222c6a6a40a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f23765879e51713c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F23765879E51713C,
        GROUP_NAME,
        "count_rust_iconfile_script_f23765879e51713c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f23765879e51713c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f23765879e51713c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f23765879e51713c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f23765879e51713c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f23765879e51713c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f23765879e51713c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f23765879e51713c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f23765879e51713c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f23765879e51713c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f23765879e51713c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f23765879e51713c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f23765879e51713c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f23765879e51713c)]
    fn rust_f23765879e51713c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f23765879e51713c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f23765879e51713c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F23765879E51713C,
        GROUP_NAME,
        "count_rust_iconfile_script_f23765879e51713c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f23765879e51713c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f23765879e51713c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f23765879e51713c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f23765879e51713c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f23765879e51713c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f23765879e51713c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f23765879e51713c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f23765879e51713c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f23765879e51713c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f23765879e51713c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f23765879e51713c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f23765879e51713c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f23765879e51713c)]
    fn reference_f23765879e51713c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f23765879e51713c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd58f31771af6f3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD58F31771AF6F3C,
        GROUP_NAME,
        "count_rust_quest_3_fd58f31771af6f3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd58f31771af6f3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd58f31771af6f3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd58f31771af6f3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd58f31771af6f3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd58f31771af6f3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd58f31771af6f3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd58f31771af6f3c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd58f31771af6f3c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd58f31771af6f3c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd58f31771af6f3c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd58f31771af6f3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd58f31771af6f3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd58f31771af6f3c)]
    fn rust_fd58f31771af6f3c(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd58f31771af6f3c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd58f31771af6f3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD58F31771AF6F3C,
        GROUP_NAME,
        "count_rust_quest_3_fd58f31771af6f3c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd58f31771af6f3c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd58f31771af6f3c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd58f31771af6f3c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd58f31771af6f3c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd58f31771af6f3c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd58f31771af6f3c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd58f31771af6f3c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd58f31771af6f3c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd58f31771af6f3c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd58f31771af6f3c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd58f31771af6f3c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd58f31771af6f3c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd58f31771af6f3c)]
    fn reference_fd58f31771af6f3c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd58f31771af6f3c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd58f41771af70ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD58F41771AF70EF,
        GROUP_NAME,
        "count_rust_quest_2_fd58f41771af70ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd58f41771af70ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd58f41771af70ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd58f41771af70ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd58f41771af70ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd58f41771af70ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd58f41771af70ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd58f41771af70ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd58f41771af70ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd58f41771af70ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd58f41771af70ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd58f41771af70ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd58f41771af70ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd58f41771af70ef)]
    fn rust_fd58f41771af70ef(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd58f41771af70ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd58f41771af70ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD58F41771AF70EF,
        GROUP_NAME,
        "count_rust_quest_2_fd58f41771af70ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd58f41771af70ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd58f41771af70ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd58f41771af70ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd58f41771af70ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd58f41771af70ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd58f41771af70ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd58f41771af70ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd58f41771af70ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd58f41771af70ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd58f41771af70ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd58f41771af70ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd58f41771af70ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd58f41771af70ef)]
    fn reference_fd58f41771af70ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd58f41771af70ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff459e1a1d7ef4ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF459E1A1D7EF4EC,
        GROUP_NAME,
        "count_rust_scomma_kbd101_sys_ff459e1a1d7ef4ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff459e1a1d7ef4ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff459e1a1d7ef4ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff459e1a1d7ef4ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff459e1a1d7ef4ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff459e1a1d7ef4ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff459e1a1d7ef4ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff459e1a1d7ef4ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff459e1a1d7ef4ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff459e1a1d7ef4ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff459e1a1d7ef4ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff459e1a1d7ef4ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff459e1a1d7ef4ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff459e1a1d7ef4ec)]
    fn rust_ff459e1a1d7ef4ec(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff459e1a1d7ef4ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff459e1a1d7ef4ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF459E1A1D7EF4EC,
        GROUP_NAME,
        "count_rust_scomma_kbd101_sys_ff459e1a1d7ef4ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff459e1a1d7ef4ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff459e1a1d7ef4ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff459e1a1d7ef4ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff459e1a1d7ef4ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff459e1a1d7ef4ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff459e1a1d7ef4ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff459e1a1d7ef4ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff459e1a1d7ef4ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff459e1a1d7ef4ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff459e1a1d7ef4ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff459e1a1d7ef4ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff459e1a1d7ef4ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff459e1a1d7ef4ec)]
    fn reference_ff459e1a1d7ef4ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff459e1a1d7ef4ec"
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
                criterion::BenchmarkId::new(RUST_BE8212F49CC5B18A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be8212f49cc5b18a(regime);
                    bencher.iter(|| rust_be8212f49cc5b18a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE8212F49CC5B18A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be8212f49cc5b18a(regime);
                    bencher.iter(|| reference_be8212f49cc5b18a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE8916F49CCBD704.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be8916f49ccbd704(regime);
                    bencher.iter(|| rust_be8916f49ccbd704(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE8916F49CCBD704.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be8916f49ccbd704(regime);
                    bencher.iter(|| reference_be8916f49ccbd704(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEB78BF70A41229D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_beb78bf70a41229d(regime);
                    bencher.iter(|| rust_beb78bf70a41229d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEB78BF70A41229D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_beb78bf70a41229d(regime);
                    bencher.iter(|| reference_beb78bf70a41229d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1CA9B948BAD2340.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1ca9b948bad2340(regime);
                    bencher.iter(|| rust_c1ca9b948bad2340(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1CA9B948BAD2340.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1ca9b948bad2340(regime);
                    bencher.iter(|| reference_c1ca9b948bad2340(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C57E210EBBA6C3C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c57e210ebba6c3c4(regime);
                    bencher.iter(|| rust_c57e210ebba6c3c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C57E210EBBA6C3C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c57e210ebba6c3c4(regime);
                    bencher.iter(|| reference_c57e210ebba6c3c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C74E8775F65E90DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c74e8775f65e90dd(regime);
                    bencher.iter(|| rust_c74e8775f65e90dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C74E8775F65E90DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c74e8775f65e90dd(regime);
                    bencher.iter(|| reference_c74e8775f65e90dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF112CA71F796DF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf112ca71f796df9(regime);
                    bencher.iter(|| rust_cf112ca71f796df9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF112CA71F796DF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf112ca71f796df9(regime);
                    bencher.iter(|| reference_cf112ca71f796df9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D663A6F5A0137C7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d663a6f5a0137c7a(regime);
                    bencher.iter(|| rust_d663a6f5a0137c7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D663A6F5A0137C7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d663a6f5a0137c7a(regime);
                    bencher.iter(|| reference_d663a6f5a0137c7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E055B889AF382FC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e055b889af382fc1(regime);
                    bencher.iter(|| rust_e055b889af382fc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E055B889AF382FC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e055b889af382fc1(regime);
                    bencher.iter(|| reference_e055b889af382fc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1E3845AE93782FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1e3845ae93782fe(regime);
                    bencher.iter(|| rust_e1e3845ae93782fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1E3845AE93782FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1e3845ae93782fe(regime);
                    bencher.iter(|| reference_e1e3845ae93782fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3E0CC68F410683E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3e0cc68f410683e(regime);
                    bencher.iter(|| rust_e3e0cc68f410683e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3E0CC68F410683E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3e0cc68f410683e(regime);
                    bencher.iter(|| reference_e3e0cc68f410683e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E60B0821903371EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e60b0821903371ef(regime);
                    bencher.iter(|| rust_e60b0821903371ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E60B0821903371EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e60b0821903371ef(regime);
                    bencher.iter(|| reference_e60b0821903371ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC5F408756F10FF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec5f408756f10ff2(regime);
                    bencher.iter(|| rust_ec5f408756f10ff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC5F408756F10FF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec5f408756f10ff2(regime);
                    bencher.iter(|| reference_ec5f408756f10ff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1A06222C6A6A40A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1a06222c6a6a40a(regime);
                    bencher.iter(|| rust_f1a06222c6a6a40a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1A06222C6A6A40A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1a06222c6a6a40a(regime);
                    bencher.iter(|| reference_f1a06222c6a6a40a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F23765879E51713C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f23765879e51713c(regime);
                    bencher.iter(|| rust_f23765879e51713c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F23765879E51713C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f23765879e51713c(regime);
                    bencher.iter(|| reference_f23765879e51713c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD58F31771AF6F3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd58f31771af6f3c(regime);
                    bencher.iter(|| rust_fd58f31771af6f3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD58F31771AF6F3C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd58f31771af6f3c(regime);
                    bencher.iter(|| reference_fd58f31771af6f3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD58F41771AF70EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd58f41771af70ef(regime);
                    bencher.iter(|| rust_fd58f41771af70ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD58F41771AF70EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd58f41771af70ef(regime);
                    bencher.iter(|| reference_fd58f41771af70ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF459E1A1D7EF4EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff459e1a1d7ef4ec(regime);
                    bencher.iter(|| rust_ff459e1a1d7ef4ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF459E1A1D7EF4EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff459e1a1d7ef4ec(regime);
                    bencher.iter(|| reference_ff459e1a1d7ef4ec(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_BE8212F49CC5B18A , REFERENCE_BE8212F49CC5B18A , RUST_BE8916F49CCBD704 , REFERENCE_BE8916F49CCBD704 , RUST_BEB78BF70A41229D , REFERENCE_BEB78BF70A41229D , RUST_C1CA9B948BAD2340 , REFERENCE_C1CA9B948BAD2340 , RUST_C57E210EBBA6C3C4 , REFERENCE_C57E210EBBA6C3C4 , RUST_C74E8775F65E90DD , REFERENCE_C74E8775F65E90DD , RUST_CF112CA71F796DF9 , REFERENCE_CF112CA71F796DF9 , RUST_D663A6F5A0137C7A , REFERENCE_D663A6F5A0137C7A , RUST_E055B889AF382FC1 , REFERENCE_E055B889AF382FC1 , RUST_E1E3845AE93782FE , REFERENCE_E1E3845AE93782FE , RUST_E3E0CC68F410683E , REFERENCE_E3E0CC68F410683E , RUST_E60B0821903371EF , REFERENCE_E60B0821903371EF , RUST_EC5F408756F10FF2 , REFERENCE_EC5F408756F10FF2 , RUST_F1A06222C6A6A40A , REFERENCE_F1A06222C6A6A40A , RUST_F23765879E51713C , REFERENCE_F23765879E51713C , RUST_FD58F31771AF6F3C , REFERENCE_FD58F31771AF6F3C , RUST_FD58F41771AF70EF , REFERENCE_FD58F41771AF70EF , RUST_FF459E1A1D7EF4EC , REFERENCE_FF459E1A1D7EF4EC] , } , } ,);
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
