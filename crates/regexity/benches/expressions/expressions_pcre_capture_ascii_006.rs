//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_capture_ascii_006";
regexity::regex!(Native0, "; Build/(Nook)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "; Build/(Nook)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, " (Rivo) RHYTHM", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, " (Rivo) RHYTHM", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\- (C)hecking components", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\- (C)hecking components", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, " (VLC) for", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, " (VLC) for", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\((iOS);", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\((iOS);", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "Microsoft Office (Word) 2014", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "Microsoft Office (Word) 2014", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\((Bada);", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\((Bada);", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "X11; (Datanyze); Linux", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "X11; (Datanyze); Linux", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\- (A)ctivating hiding system", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\- (A)ctivating hiding system", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\#(S)trings", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\#(S)trings", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "; HTC(X06HT) Build", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "; HTC(X06HT) Build", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\#(G)UID", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\#(G)UID", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "request = JSON::PP->new->utf8(1)->allow",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "request = JSON::PP->new->utf8(1)->allow",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\#(B)lob", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\#(B)lob", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
static ENTRIES: [support::Entry; 14usize] = [
    support::Entry {
        local: 0usize,
        index: 3768usize,
        id: "d1d9aefe39176e23",
        pattern: "; Build/(Nook)",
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
        index: 121usize,
        id: "05517ba2a29be91e",
        pattern: " (Rivo) RHYTHM",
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
        index: 6583usize,
        id: "0fa4908de9b6341b",
        pattern: "\\- (C)hecking components",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 123usize,
        id: "19ce31b2fc8738c0",
        pattern: " (VLC) for",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 6402usize,
        id: "31e1eb2442e0cd70",
        pattern: "\\((iOS);",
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
        index: 4971usize,
        id: "37412f76befa89cf",
        pattern: "Microsoft Office (Word) 2014",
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
        index: 6385usize,
        id: "3faca4461d6da7cd",
        pattern: "\\((Bada);",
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
        index: 5268usize,
        id: "6a7f665b37868140",
        pattern: "X11; (Datanyze); Linux",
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
        index: 6582usize,
        id: "6ca7f71422c4480b",
        pattern: "\\- (A)ctivating hiding system",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 6238usize,
        id: "ae8870c1f517fa3f",
        pattern: "\\#(S)trings",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_ShadowTech.yar",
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
        index: 3769usize,
        id: "d524b012872f89a0",
        pattern: "; HTC(X06HT) Build",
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
        index: 6237usize,
        id: "e06a56d730c0ca0e",
        pattern: "\\#(G)UID",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_ShadowTech.yar",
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
        index: 13703usize,
        id: "e9d710ef378fee8e",
        pattern: "request = JSON::PP->new->utf8(1)->allow",
        engine: "Perl Regexp",
        url: "https://github.com/sullo/nikto/blob/312645d873478a77986627ab1fc8cffe595e85d4/program/utils/replay.pl",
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
        index: 6236usize,
        id: "f2d2ce1252a0b032",
        pattern: "\\#(B)lob",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_ShadowTech.yar",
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
];
mod measurements {
    use super::*;
    fn setup_rust_d1d9aefe39176e23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1D9AEFE39176E23,
        GROUP_NAME,
        "count_rust_build_nook_d1d9aefe39176e23"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1d9aefe39176e23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1d9aefe39176e23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1d9aefe39176e23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1d9aefe39176e23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1d9aefe39176e23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1d9aefe39176e23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1d9aefe39176e23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1d9aefe39176e23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1d9aefe39176e23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1d9aefe39176e23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1d9aefe39176e23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1d9aefe39176e23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1d9aefe39176e23)]
    fn rust_d1d9aefe39176e23(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1d9aefe39176e23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1d9aefe39176e23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1D9AEFE39176E23,
        GROUP_NAME,
        "count_rust_build_nook_d1d9aefe39176e23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1d9aefe39176e23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1d9aefe39176e23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1d9aefe39176e23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1d9aefe39176e23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1d9aefe39176e23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1d9aefe39176e23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1d9aefe39176e23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1d9aefe39176e23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1d9aefe39176e23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1d9aefe39176e23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1d9aefe39176e23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1d9aefe39176e23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1d9aefe39176e23)]
    fn reference_d1d9aefe39176e23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1d9aefe39176e23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05517ba2a29be91e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05517BA2A29BE91E,
        GROUP_NAME,
        "count_rust_rivo_rhythm_05517ba2a29be91e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05517ba2a29be91e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05517ba2a29be91e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05517ba2a29be91e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05517ba2a29be91e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05517ba2a29be91e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05517ba2a29be91e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05517ba2a29be91e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05517ba2a29be91e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05517ba2a29be91e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05517ba2a29be91e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05517ba2a29be91e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05517ba2a29be91e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05517ba2a29be91e)]
    fn rust_05517ba2a29be91e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05517ba2a29be91e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05517ba2a29be91e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05517BA2A29BE91E,
        GROUP_NAME,
        "count_rust_rivo_rhythm_05517ba2a29be91e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05517ba2a29be91e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05517ba2a29be91e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05517ba2a29be91e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05517ba2a29be91e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05517ba2a29be91e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05517ba2a29be91e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05517ba2a29be91e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05517ba2a29be91e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05517ba2a29be91e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05517ba2a29be91e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05517ba2a29be91e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05517ba2a29be91e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05517ba2a29be91e)]
    fn reference_05517ba2a29be91e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05517ba2a29be91e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fa4908de9b6341b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FA4908DE9B6341B,
        GROUP_NAME,
        "count_rust_c_hecking_components_0fa4908de9b6341b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fa4908de9b6341b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fa4908de9b6341b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fa4908de9b6341b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fa4908de9b6341b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fa4908de9b6341b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fa4908de9b6341b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fa4908de9b6341b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fa4908de9b6341b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fa4908de9b6341b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fa4908de9b6341b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fa4908de9b6341b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fa4908de9b6341b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fa4908de9b6341b)]
    fn rust_0fa4908de9b6341b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fa4908de9b6341b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fa4908de9b6341b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FA4908DE9B6341B,
        GROUP_NAME,
        "count_rust_c_hecking_components_0fa4908de9b6341b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fa4908de9b6341b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fa4908de9b6341b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fa4908de9b6341b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fa4908de9b6341b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fa4908de9b6341b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fa4908de9b6341b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fa4908de9b6341b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fa4908de9b6341b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fa4908de9b6341b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fa4908de9b6341b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fa4908de9b6341b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fa4908de9b6341b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fa4908de9b6341b)]
    fn reference_0fa4908de9b6341b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fa4908de9b6341b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19ce31b2fc8738c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19CE31B2FC8738C0,
        GROUP_NAME,
        "count_rust_vlc_for_19ce31b2fc8738c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19ce31b2fc8738c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19ce31b2fc8738c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19ce31b2fc8738c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19ce31b2fc8738c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19ce31b2fc8738c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19ce31b2fc8738c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19ce31b2fc8738c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19ce31b2fc8738c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19ce31b2fc8738c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19ce31b2fc8738c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19ce31b2fc8738c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19ce31b2fc8738c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19ce31b2fc8738c0)]
    fn rust_19ce31b2fc8738c0(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19ce31b2fc8738c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19ce31b2fc8738c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19CE31B2FC8738C0,
        GROUP_NAME,
        "count_rust_vlc_for_19ce31b2fc8738c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19ce31b2fc8738c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19ce31b2fc8738c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19ce31b2fc8738c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19ce31b2fc8738c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19ce31b2fc8738c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19ce31b2fc8738c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19ce31b2fc8738c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19ce31b2fc8738c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19ce31b2fc8738c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19ce31b2fc8738c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19ce31b2fc8738c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19ce31b2fc8738c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19ce31b2fc8738c0)]
    fn reference_19ce31b2fc8738c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19ce31b2fc8738c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31e1eb2442e0cd70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_31E1EB2442E0CD70, GROUP_NAME, "count_rust_ios_31e1eb2442e0cd70")]
    #[bench::empty(args = (0usize), setup = setup_rust_31e1eb2442e0cd70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31e1eb2442e0cd70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31e1eb2442e0cd70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31e1eb2442e0cd70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31e1eb2442e0cd70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31e1eb2442e0cd70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31e1eb2442e0cd70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31e1eb2442e0cd70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31e1eb2442e0cd70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31e1eb2442e0cd70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31e1eb2442e0cd70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31e1eb2442e0cd70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31e1eb2442e0cd70)]
    fn rust_31e1eb2442e0cd70(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31e1eb2442e0cd70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31e1eb2442e0cd70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31E1EB2442E0CD70,
        GROUP_NAME,
        "count_rust_ios_31e1eb2442e0cd70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31e1eb2442e0cd70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31e1eb2442e0cd70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31e1eb2442e0cd70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31e1eb2442e0cd70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31e1eb2442e0cd70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31e1eb2442e0cd70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31e1eb2442e0cd70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31e1eb2442e0cd70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31e1eb2442e0cd70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31e1eb2442e0cd70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31e1eb2442e0cd70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31e1eb2442e0cd70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31e1eb2442e0cd70)]
    fn reference_31e1eb2442e0cd70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31e1eb2442e0cd70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37412f76befa89cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37412F76BEFA89CF,
        GROUP_NAME,
        "count_rust_microsoft_office_word_2014_37412f76befa89cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37412f76befa89cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37412f76befa89cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37412f76befa89cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37412f76befa89cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37412f76befa89cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37412f76befa89cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37412f76befa89cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37412f76befa89cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37412f76befa89cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37412f76befa89cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37412f76befa89cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37412f76befa89cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37412f76befa89cf)]
    fn rust_37412f76befa89cf(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37412f76befa89cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37412f76befa89cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37412F76BEFA89CF,
        GROUP_NAME,
        "count_rust_microsoft_office_word_2014_37412f76befa89cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37412f76befa89cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37412f76befa89cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37412f76befa89cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37412f76befa89cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37412f76befa89cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37412f76befa89cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37412f76befa89cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37412f76befa89cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37412f76befa89cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37412f76befa89cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37412f76befa89cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37412f76befa89cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37412f76befa89cf)]
    fn reference_37412f76befa89cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37412f76befa89cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3faca4461d6da7cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3FACA4461D6DA7CD, GROUP_NAME, "count_rust_bada_3faca4461d6da7cd")]
    #[bench::empty(args = (0usize), setup = setup_rust_3faca4461d6da7cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3faca4461d6da7cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3faca4461d6da7cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3faca4461d6da7cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3faca4461d6da7cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3faca4461d6da7cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3faca4461d6da7cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3faca4461d6da7cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3faca4461d6da7cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3faca4461d6da7cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3faca4461d6da7cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3faca4461d6da7cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3faca4461d6da7cd)]
    fn rust_3faca4461d6da7cd(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3faca4461d6da7cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3faca4461d6da7cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FACA4461D6DA7CD,
        GROUP_NAME,
        "count_rust_bada_3faca4461d6da7cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3faca4461d6da7cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3faca4461d6da7cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3faca4461d6da7cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3faca4461d6da7cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3faca4461d6da7cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3faca4461d6da7cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3faca4461d6da7cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3faca4461d6da7cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3faca4461d6da7cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3faca4461d6da7cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3faca4461d6da7cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3faca4461d6da7cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3faca4461d6da7cd)]
    fn reference_3faca4461d6da7cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3faca4461d6da7cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a7f665b37868140(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A7F665B37868140,
        GROUP_NAME,
        "count_rust_x11_datanyze_linux_6a7f665b37868140"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a7f665b37868140)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a7f665b37868140)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a7f665b37868140)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a7f665b37868140)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a7f665b37868140)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a7f665b37868140)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a7f665b37868140)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a7f665b37868140)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a7f665b37868140)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a7f665b37868140)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a7f665b37868140)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a7f665b37868140)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a7f665b37868140)]
    fn rust_6a7f665b37868140(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a7f665b37868140"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a7f665b37868140(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A7F665B37868140,
        GROUP_NAME,
        "count_rust_x11_datanyze_linux_6a7f665b37868140"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a7f665b37868140)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a7f665b37868140)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a7f665b37868140)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a7f665b37868140)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a7f665b37868140)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a7f665b37868140)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a7f665b37868140)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a7f665b37868140)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a7f665b37868140)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a7f665b37868140)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a7f665b37868140)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a7f665b37868140)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a7f665b37868140)]
    fn reference_6a7f665b37868140(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a7f665b37868140"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ca7f71422c4480b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6CA7F71422C4480B,
        GROUP_NAME,
        "count_rust_a_ctivating_hiding_system_6ca7f71422c4480b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ca7f71422c4480b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ca7f71422c4480b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ca7f71422c4480b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ca7f71422c4480b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ca7f71422c4480b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ca7f71422c4480b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ca7f71422c4480b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ca7f71422c4480b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ca7f71422c4480b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ca7f71422c4480b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ca7f71422c4480b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ca7f71422c4480b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ca7f71422c4480b)]
    fn rust_6ca7f71422c4480b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ca7f71422c4480b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ca7f71422c4480b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CA7F71422C4480B,
        GROUP_NAME,
        "count_rust_a_ctivating_hiding_system_6ca7f71422c4480b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ca7f71422c4480b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ca7f71422c4480b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ca7f71422c4480b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ca7f71422c4480b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ca7f71422c4480b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ca7f71422c4480b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ca7f71422c4480b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ca7f71422c4480b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ca7f71422c4480b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ca7f71422c4480b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ca7f71422c4480b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ca7f71422c4480b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ca7f71422c4480b)]
    fn reference_6ca7f71422c4480b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ca7f71422c4480b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae8870c1f517fa3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE8870C1F517FA3F,
        GROUP_NAME,
        "count_rust_s_trings_ae8870c1f517fa3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae8870c1f517fa3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae8870c1f517fa3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae8870c1f517fa3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae8870c1f517fa3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae8870c1f517fa3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae8870c1f517fa3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae8870c1f517fa3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae8870c1f517fa3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae8870c1f517fa3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae8870c1f517fa3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae8870c1f517fa3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae8870c1f517fa3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae8870c1f517fa3f)]
    fn rust_ae8870c1f517fa3f(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae8870c1f517fa3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae8870c1f517fa3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE8870C1F517FA3F,
        GROUP_NAME,
        "count_rust_s_trings_ae8870c1f517fa3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae8870c1f517fa3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae8870c1f517fa3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae8870c1f517fa3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae8870c1f517fa3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae8870c1f517fa3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae8870c1f517fa3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae8870c1f517fa3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae8870c1f517fa3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae8870c1f517fa3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae8870c1f517fa3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae8870c1f517fa3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae8870c1f517fa3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae8870c1f517fa3f)]
    fn reference_ae8870c1f517fa3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae8870c1f517fa3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d524b012872f89a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D524B012872F89A0,
        GROUP_NAME,
        "count_rust_htc_x06ht_build_d524b012872f89a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d524b012872f89a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d524b012872f89a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d524b012872f89a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d524b012872f89a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d524b012872f89a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d524b012872f89a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d524b012872f89a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d524b012872f89a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d524b012872f89a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d524b012872f89a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d524b012872f89a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d524b012872f89a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d524b012872f89a0)]
    fn rust_d524b012872f89a0(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d524b012872f89a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d524b012872f89a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D524B012872F89A0,
        GROUP_NAME,
        "count_rust_htc_x06ht_build_d524b012872f89a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d524b012872f89a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d524b012872f89a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d524b012872f89a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d524b012872f89a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d524b012872f89a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d524b012872f89a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d524b012872f89a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d524b012872f89a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d524b012872f89a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d524b012872f89a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d524b012872f89a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d524b012872f89a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d524b012872f89a0)]
    fn reference_d524b012872f89a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d524b012872f89a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e06a56d730c0ca0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E06A56D730C0CA0E, GROUP_NAME, "count_rust_g_uid_e06a56d730c0ca0e")]
    #[bench::empty(args = (0usize), setup = setup_rust_e06a56d730c0ca0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e06a56d730c0ca0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e06a56d730c0ca0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e06a56d730c0ca0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e06a56d730c0ca0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e06a56d730c0ca0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e06a56d730c0ca0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e06a56d730c0ca0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e06a56d730c0ca0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e06a56d730c0ca0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e06a56d730c0ca0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e06a56d730c0ca0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e06a56d730c0ca0e)]
    fn rust_e06a56d730c0ca0e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e06a56d730c0ca0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e06a56d730c0ca0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E06A56D730C0CA0E,
        GROUP_NAME,
        "count_rust_g_uid_e06a56d730c0ca0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e06a56d730c0ca0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e06a56d730c0ca0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e06a56d730c0ca0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e06a56d730c0ca0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e06a56d730c0ca0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e06a56d730c0ca0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e06a56d730c0ca0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e06a56d730c0ca0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e06a56d730c0ca0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e06a56d730c0ca0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e06a56d730c0ca0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e06a56d730c0ca0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e06a56d730c0ca0e)]
    fn reference_e06a56d730c0ca0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e06a56d730c0ca0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9d710ef378fee8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9D710EF378FEE8E,
        GROUP_NAME,
        "count_rust_request_json_pp_new_e9d710ef378fee8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9d710ef378fee8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9d710ef378fee8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9d710ef378fee8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9d710ef378fee8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9d710ef378fee8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9d710ef378fee8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9d710ef378fee8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9d710ef378fee8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9d710ef378fee8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9d710ef378fee8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9d710ef378fee8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9d710ef378fee8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9d710ef378fee8e)]
    fn rust_e9d710ef378fee8e(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9d710ef378fee8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9d710ef378fee8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9D710EF378FEE8E,
        GROUP_NAME,
        "count_rust_request_json_pp_new_e9d710ef378fee8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9d710ef378fee8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9d710ef378fee8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9d710ef378fee8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9d710ef378fee8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9d710ef378fee8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9d710ef378fee8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9d710ef378fee8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9d710ef378fee8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9d710ef378fee8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9d710ef378fee8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9d710ef378fee8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9d710ef378fee8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9d710ef378fee8e)]
    fn reference_e9d710ef378fee8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9d710ef378fee8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2d2ce1252a0b032(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F2D2CE1252A0B032, GROUP_NAME, "count_rust_b_lob_f2d2ce1252a0b032")]
    #[bench::empty(args = (0usize), setup = setup_rust_f2d2ce1252a0b032)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2d2ce1252a0b032)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2d2ce1252a0b032)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2d2ce1252a0b032)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2d2ce1252a0b032)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2d2ce1252a0b032)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2d2ce1252a0b032)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2d2ce1252a0b032)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2d2ce1252a0b032)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2d2ce1252a0b032)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2d2ce1252a0b032)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2d2ce1252a0b032)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2d2ce1252a0b032)]
    fn rust_f2d2ce1252a0b032(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2d2ce1252a0b032"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2d2ce1252a0b032(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2D2CE1252A0B032,
        GROUP_NAME,
        "count_rust_b_lob_f2d2ce1252a0b032"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2d2ce1252a0b032)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2d2ce1252a0b032)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2d2ce1252a0b032)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2d2ce1252a0b032)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2d2ce1252a0b032)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2d2ce1252a0b032)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2d2ce1252a0b032)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2d2ce1252a0b032)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2d2ce1252a0b032)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2d2ce1252a0b032)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2d2ce1252a0b032)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2d2ce1252a0b032)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2d2ce1252a0b032)]
    fn reference_f2d2ce1252a0b032(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2d2ce1252a0b032"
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
                criterion::BenchmarkId::new(RUST_D1D9AEFE39176E23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1d9aefe39176e23(regime);
                    bencher.iter(|| rust_d1d9aefe39176e23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1D9AEFE39176E23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1d9aefe39176e23(regime);
                    bencher.iter(|| reference_d1d9aefe39176e23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05517BA2A29BE91E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05517ba2a29be91e(regime);
                    bencher.iter(|| rust_05517ba2a29be91e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05517BA2A29BE91E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05517ba2a29be91e(regime);
                    bencher.iter(|| reference_05517ba2a29be91e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FA4908DE9B6341B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fa4908de9b6341b(regime);
                    bencher.iter(|| rust_0fa4908de9b6341b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FA4908DE9B6341B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fa4908de9b6341b(regime);
                    bencher.iter(|| reference_0fa4908de9b6341b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19CE31B2FC8738C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19ce31b2fc8738c0(regime);
                    bencher.iter(|| rust_19ce31b2fc8738c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19CE31B2FC8738C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19ce31b2fc8738c0(regime);
                    bencher.iter(|| reference_19ce31b2fc8738c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31E1EB2442E0CD70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31e1eb2442e0cd70(regime);
                    bencher.iter(|| rust_31e1eb2442e0cd70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31E1EB2442E0CD70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31e1eb2442e0cd70(regime);
                    bencher.iter(|| reference_31e1eb2442e0cd70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37412F76BEFA89CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37412f76befa89cf(regime);
                    bencher.iter(|| rust_37412f76befa89cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37412F76BEFA89CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37412f76befa89cf(regime);
                    bencher.iter(|| reference_37412f76befa89cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FACA4461D6DA7CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3faca4461d6da7cd(regime);
                    bencher.iter(|| rust_3faca4461d6da7cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FACA4461D6DA7CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3faca4461d6da7cd(regime);
                    bencher.iter(|| reference_3faca4461d6da7cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A7F665B37868140.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a7f665b37868140(regime);
                    bencher.iter(|| rust_6a7f665b37868140(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A7F665B37868140.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a7f665b37868140(regime);
                    bencher.iter(|| reference_6a7f665b37868140(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CA7F71422C4480B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ca7f71422c4480b(regime);
                    bencher.iter(|| rust_6ca7f71422c4480b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CA7F71422C4480B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ca7f71422c4480b(regime);
                    bencher.iter(|| reference_6ca7f71422c4480b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE8870C1F517FA3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae8870c1f517fa3f(regime);
                    bencher.iter(|| rust_ae8870c1f517fa3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE8870C1F517FA3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae8870c1f517fa3f(regime);
                    bencher.iter(|| reference_ae8870c1f517fa3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D524B012872F89A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d524b012872f89a0(regime);
                    bencher.iter(|| rust_d524b012872f89a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D524B012872F89A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d524b012872f89a0(regime);
                    bencher.iter(|| reference_d524b012872f89a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E06A56D730C0CA0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e06a56d730c0ca0e(regime);
                    bencher.iter(|| rust_e06a56d730c0ca0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E06A56D730C0CA0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e06a56d730c0ca0e(regime);
                    bencher.iter(|| reference_e06a56d730c0ca0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9D710EF378FEE8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9d710ef378fee8e(regime);
                    bencher.iter(|| rust_e9d710ef378fee8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9D710EF378FEE8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9d710ef378fee8e(regime);
                    bencher.iter(|| reference_e9d710ef378fee8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2D2CE1252A0B032.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2d2ce1252a0b032(regime);
                    bencher.iter(|| rust_f2d2ce1252a0b032(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2D2CE1252A0B032.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2d2ce1252a0b032(regime);
                    bencher.iter(|| reference_f2d2ce1252a0b032(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_D1D9AEFE39176E23 , REFERENCE_D1D9AEFE39176E23 , RUST_05517BA2A29BE91E , REFERENCE_05517BA2A29BE91E , RUST_0FA4908DE9B6341B , REFERENCE_0FA4908DE9B6341B , RUST_19CE31B2FC8738C0 , REFERENCE_19CE31B2FC8738C0 , RUST_31E1EB2442E0CD70 , REFERENCE_31E1EB2442E0CD70 , RUST_37412F76BEFA89CF , REFERENCE_37412F76BEFA89CF , RUST_3FACA4461D6DA7CD , REFERENCE_3FACA4461D6DA7CD , RUST_6A7F665B37868140 , REFERENCE_6A7F665B37868140 , RUST_6CA7F71422C4480B , REFERENCE_6CA7F71422C4480B , RUST_AE8870C1F517FA3F , REFERENCE_AE8870C1F517FA3F , RUST_D524B012872F89A0 , REFERENCE_D524B012872F89A0 , RUST_E06A56D730C0CA0E , REFERENCE_E06A56D730C0CA0E , RUST_E9D710EF378FEE8E , REFERENCE_E9D710EF378FEE8E , RUST_F2D2CE1252A0B032 , REFERENCE_F2D2CE1252A0B032] , } , } ,);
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
