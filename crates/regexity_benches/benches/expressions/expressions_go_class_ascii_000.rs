//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_class_ascii_000";
regexity::regex!(Native0, "([/:])", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([/:])", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(?i)(alt-),", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(?i)(alt-),", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([A-Za-z])-\\n([A-Za-z])", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([A-Za-z])-\\n([A-Za-z])", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(?i)edge", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(?i)edge", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\$([1-9])", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\$([1-9])", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "HTTP/([0-9]) ", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "HTTP/([0-9]) ", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "-[A-Za-z]", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "-[A-Za-z]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\(\\?[a-zA-Z]", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\(\\?[a-zA-Z]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(?i)<!-- more -->", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(?i)<!-- more -->", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[/\\\\<>:\"|?*]", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[/\\\\<>:\"|?*]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[&|<>()^%!\"]", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[&|<>()^%!\"]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[\\\\/:\"<>|?*]", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[\\\\/:\"<>|?*]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(?i)[<>:\"/\\\\|?*\\x{0000}-\\x{001F}]",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(?i)[<>:\"/\\\\|?*\\x{0000}-\\x{001F}]",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[\"\n\r\t]", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[\"\n\r\t]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[\"/\\\\:;|=,\\+\\*\\?<>@\\[\\]]", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[\"/\\\\:;|=,\\+\\*\\?<>@\\[\\]]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[.-]", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[.-]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[\\\\/:*?<>]", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[\\\\/:*?<>]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
static ENTRIES: [support::Entry; 17usize] = [
    support::Entry {
        local: 0usize,
        index: 2314usize,
        id: "e2263c2ea75f4af7",
        pattern: "([/:])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/git/client.go",
        dialect: "go",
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
        index: 1465usize,
        id: "576a9f67ce31db21",
        pattern: "(?i)(alt-),",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/options.go",
        dialect: "go",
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
        index: 16329usize,
        id: "ddaa7ed1aa6bec18",
        pattern: "([A-Za-z])-\\n([A-Za-z])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/PepsiCo24/AGI_Saber/blob/c76353e87d995c46edad6f25d3ac06c7bb3ea091/internal/domain/document/parser.go#L24",
        dialect: "go",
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
        index: 16465usize,
        id: "35b927d70cb329b7",
        pattern: "(?i)edge",
        engine: "Go regexp (RE2)",
        url: "https://github.com/theopenlane/core/blob/c53c07b8c7181ed0fffb9f339e39e35b881a7e2e/internal/ent/generate/entdrop/main.go#L764",
        dialect: "go",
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
        index: 6252usize,
        id: "2783f540b1bcbc33",
        pattern: "\\$([1-9])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/middlewares/ingressnginx/snippet/action.go",
        dialect: "go",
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
        index: 4874usize,
        id: "87e373cb3488672f",
        pattern: "HTTP/([0-9]) ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/protocols/offlinehttp/read_response.go",
        dialect: "go",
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
        index: 15840usize,
        id: "5d86fc1bb2668ec0",
        pattern: "-[A-Za-z]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Rescenix/ResceneAgent/blob/f9fc278769c199c2d03993ed30b8c5a5d2c2474c/main-backend/internal/handler/updater.go#L606",
        dialect: "go",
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
        index: 16555usize,
        id: "9ea394d7323e0118",
        pattern: "\\(\\?[a-zA-Z]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/modu-ai/moai-adk/blob/48239c7dc7428c8751a04f6321887c2d36123884/internal/hook/security/prefilter.go#L365",
        dialect: "go",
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
        index: 1473usize,
        id: "2f5a3a162f040858",
        pattern: "(?i)<!-- more -->",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/commands/import.go",
        dialect: "go",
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
        index: 5471usize,
        id: "259b11fbabe26365",
        pattern: "[/\\\\<>:\"|?*]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/helper/funcs.go",
        dialect: "go",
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
        index: 5368usize,
        id: "288ff79f097b11ea",
        pattern: "[&|<>()^%!\"]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/util/util_windows.go",
        dialect: "go",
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
        index: 5654usize,
        id: "31010c4420bc2685",
        pattern: "[\\\\/:\"<>|?*]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/api/packages/maven/maven.go",
        dialect: "go",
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
        index: 1486usize,
        id: "6024d245f51f9952",
        pattern: "(?i)[<>:\"/\\\\|?*\\x{0000}-\\x{001F}]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/util/path.go",
        dialect: "go",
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
        index: 5324usize,
        id: "70336777a553400f",
        pattern: "[\"\n\r\t]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/pkg/apis/application/v1alpha1/types.go",
        dialect: "go",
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
        index: 5335usize,
        id: "96e560557d5c82ae",
        pattern: "[\"/\\\\:;|=,\\+\\*\\?<>@\\[\\]]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/apis/core/validation/validation.go",
        dialect: "go",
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
        index: 5456usize,
        id: "ccc97c661649bcba",
        pattern: "[.-]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/lib/build/parse.go",
        dialect: "go",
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
        index: 5657usize,
        id: "ebe3242ffe3ab529",
        pattern: "[\\\\/:*?<>]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/k8s/scanner/io.go",
        dialect: "go",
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
];
mod measurements {
    use super::*;
    fn setup_rust_e2263c2ea75f4af7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2263C2EA75F4AF7,
        GROUP_NAME,
        "count_rust_pattern_e2263c2ea75f4af7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2263c2ea75f4af7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2263c2ea75f4af7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2263c2ea75f4af7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2263c2ea75f4af7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2263c2ea75f4af7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2263c2ea75f4af7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2263c2ea75f4af7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2263c2ea75f4af7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2263c2ea75f4af7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2263c2ea75f4af7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2263c2ea75f4af7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2263c2ea75f4af7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2263c2ea75f4af7)]
    fn rust_e2263c2ea75f4af7(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2263c2ea75f4af7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2263c2ea75f4af7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2263C2EA75F4AF7,
        GROUP_NAME,
        "count_rust_pattern_e2263c2ea75f4af7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2263c2ea75f4af7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2263c2ea75f4af7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2263c2ea75f4af7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2263c2ea75f4af7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2263c2ea75f4af7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2263c2ea75f4af7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2263c2ea75f4af7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2263c2ea75f4af7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2263c2ea75f4af7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2263c2ea75f4af7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2263c2ea75f4af7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2263c2ea75f4af7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2263c2ea75f4af7)]
    fn reference_e2263c2ea75f4af7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2263c2ea75f4af7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_576a9f67ce31db21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_576A9F67CE31DB21, GROUP_NAME, "count_rust_i_alt_576a9f67ce31db21")]
    #[bench::empty(args = (0usize), setup = setup_rust_576a9f67ce31db21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_576a9f67ce31db21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_576a9f67ce31db21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_576a9f67ce31db21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_576a9f67ce31db21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_576a9f67ce31db21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_576a9f67ce31db21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_576a9f67ce31db21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_576a9f67ce31db21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_576a9f67ce31db21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_576a9f67ce31db21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_576a9f67ce31db21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_576a9f67ce31db21)]
    fn rust_576a9f67ce31db21(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_576a9f67ce31db21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_576a9f67ce31db21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_576A9F67CE31DB21,
        GROUP_NAME,
        "count_rust_i_alt_576a9f67ce31db21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_576a9f67ce31db21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_576a9f67ce31db21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_576a9f67ce31db21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_576a9f67ce31db21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_576a9f67ce31db21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_576a9f67ce31db21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_576a9f67ce31db21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_576a9f67ce31db21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_576a9f67ce31db21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_576a9f67ce31db21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_576a9f67ce31db21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_576a9f67ce31db21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_576a9f67ce31db21)]
    fn reference_576a9f67ce31db21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_576a9f67ce31db21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ddaa7ed1aa6bec18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDAA7ED1AA6BEC18,
        GROUP_NAME,
        "count_rust_a_za_z_n_ddaa7ed1aa6bec18"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ddaa7ed1aa6bec18)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ddaa7ed1aa6bec18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ddaa7ed1aa6bec18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ddaa7ed1aa6bec18)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ddaa7ed1aa6bec18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ddaa7ed1aa6bec18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ddaa7ed1aa6bec18)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ddaa7ed1aa6bec18)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ddaa7ed1aa6bec18)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ddaa7ed1aa6bec18)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ddaa7ed1aa6bec18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ddaa7ed1aa6bec18)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ddaa7ed1aa6bec18)]
    fn rust_ddaa7ed1aa6bec18(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ddaa7ed1aa6bec18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ddaa7ed1aa6bec18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDAA7ED1AA6BEC18,
        GROUP_NAME,
        "count_rust_a_za_z_n_ddaa7ed1aa6bec18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ddaa7ed1aa6bec18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ddaa7ed1aa6bec18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ddaa7ed1aa6bec18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ddaa7ed1aa6bec18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ddaa7ed1aa6bec18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ddaa7ed1aa6bec18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ddaa7ed1aa6bec18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ddaa7ed1aa6bec18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ddaa7ed1aa6bec18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ddaa7ed1aa6bec18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ddaa7ed1aa6bec18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ddaa7ed1aa6bec18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ddaa7ed1aa6bec18)]
    fn reference_ddaa7ed1aa6bec18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ddaa7ed1aa6bec18"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35b927d70cb329b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35B927D70CB329B7,
        GROUP_NAME,
        "count_rust_i_edge_35b927d70cb329b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35b927d70cb329b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35b927d70cb329b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35b927d70cb329b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35b927d70cb329b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35b927d70cb329b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35b927d70cb329b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35b927d70cb329b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35b927d70cb329b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35b927d70cb329b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35b927d70cb329b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35b927d70cb329b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35b927d70cb329b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35b927d70cb329b7)]
    fn rust_35b927d70cb329b7(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35b927d70cb329b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35b927d70cb329b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35B927D70CB329B7,
        GROUP_NAME,
        "count_rust_i_edge_35b927d70cb329b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35b927d70cb329b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35b927d70cb329b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35b927d70cb329b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35b927d70cb329b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35b927d70cb329b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35b927d70cb329b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35b927d70cb329b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35b927d70cb329b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35b927d70cb329b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35b927d70cb329b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35b927d70cb329b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35b927d70cb329b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35b927d70cb329b7)]
    fn reference_35b927d70cb329b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35b927d70cb329b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2783f540b1bcbc33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2783F540B1BCBC33, GROUP_NAME, "count_rust_1_9_2783f540b1bcbc33")]
    #[bench::empty(args = (0usize), setup = setup_rust_2783f540b1bcbc33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2783f540b1bcbc33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2783f540b1bcbc33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2783f540b1bcbc33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2783f540b1bcbc33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2783f540b1bcbc33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2783f540b1bcbc33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2783f540b1bcbc33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2783f540b1bcbc33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2783f540b1bcbc33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2783f540b1bcbc33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2783f540b1bcbc33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2783f540b1bcbc33)]
    fn rust_2783f540b1bcbc33(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2783f540b1bcbc33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2783f540b1bcbc33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2783F540B1BCBC33,
        GROUP_NAME,
        "count_rust_1_9_2783f540b1bcbc33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2783f540b1bcbc33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2783f540b1bcbc33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2783f540b1bcbc33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2783f540b1bcbc33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2783f540b1bcbc33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2783f540b1bcbc33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2783f540b1bcbc33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2783f540b1bcbc33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2783f540b1bcbc33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2783f540b1bcbc33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2783f540b1bcbc33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2783f540b1bcbc33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2783f540b1bcbc33)]
    fn reference_2783f540b1bcbc33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2783f540b1bcbc33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87e373cb3488672f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87E373CB3488672F,
        GROUP_NAME,
        "count_rust_http_0_9_87e373cb3488672f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87e373cb3488672f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87e373cb3488672f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87e373cb3488672f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87e373cb3488672f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87e373cb3488672f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87e373cb3488672f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87e373cb3488672f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87e373cb3488672f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87e373cb3488672f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87e373cb3488672f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87e373cb3488672f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87e373cb3488672f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87e373cb3488672f)]
    fn rust_87e373cb3488672f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87e373cb3488672f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87e373cb3488672f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87E373CB3488672F,
        GROUP_NAME,
        "count_rust_http_0_9_87e373cb3488672f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87e373cb3488672f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87e373cb3488672f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87e373cb3488672f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87e373cb3488672f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87e373cb3488672f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87e373cb3488672f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87e373cb3488672f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87e373cb3488672f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87e373cb3488672f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87e373cb3488672f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87e373cb3488672f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87e373cb3488672f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87e373cb3488672f)]
    fn reference_87e373cb3488672f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87e373cb3488672f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d86fc1bb2668ec0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D86FC1BB2668EC0,
        GROUP_NAME,
        "count_rust_a_za_z_5d86fc1bb2668ec0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d86fc1bb2668ec0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d86fc1bb2668ec0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d86fc1bb2668ec0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d86fc1bb2668ec0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d86fc1bb2668ec0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d86fc1bb2668ec0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d86fc1bb2668ec0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d86fc1bb2668ec0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d86fc1bb2668ec0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d86fc1bb2668ec0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d86fc1bb2668ec0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d86fc1bb2668ec0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d86fc1bb2668ec0)]
    fn rust_5d86fc1bb2668ec0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d86fc1bb2668ec0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d86fc1bb2668ec0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D86FC1BB2668EC0,
        GROUP_NAME,
        "count_rust_a_za_z_5d86fc1bb2668ec0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d86fc1bb2668ec0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d86fc1bb2668ec0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d86fc1bb2668ec0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d86fc1bb2668ec0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d86fc1bb2668ec0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d86fc1bb2668ec0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d86fc1bb2668ec0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d86fc1bb2668ec0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d86fc1bb2668ec0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d86fc1bb2668ec0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d86fc1bb2668ec0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d86fc1bb2668ec0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d86fc1bb2668ec0)]
    fn reference_5d86fc1bb2668ec0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d86fc1bb2668ec0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ea394d7323e0118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9EA394D7323E0118,
        GROUP_NAME,
        "count_rust_a_za_z_9ea394d7323e0118"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ea394d7323e0118)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ea394d7323e0118)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ea394d7323e0118)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ea394d7323e0118)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ea394d7323e0118)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ea394d7323e0118)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ea394d7323e0118)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ea394d7323e0118)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ea394d7323e0118)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ea394d7323e0118)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ea394d7323e0118)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ea394d7323e0118)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ea394d7323e0118)]
    fn rust_9ea394d7323e0118(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ea394d7323e0118"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ea394d7323e0118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9EA394D7323E0118,
        GROUP_NAME,
        "count_rust_a_za_z_9ea394d7323e0118"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ea394d7323e0118)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ea394d7323e0118)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ea394d7323e0118)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ea394d7323e0118)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ea394d7323e0118)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ea394d7323e0118)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ea394d7323e0118)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ea394d7323e0118)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ea394d7323e0118)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ea394d7323e0118)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ea394d7323e0118)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ea394d7323e0118)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ea394d7323e0118)]
    fn reference_9ea394d7323e0118(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ea394d7323e0118"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f5a3a162f040858(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F5A3A162F040858,
        GROUP_NAME,
        "count_rust_i_more_2f5a3a162f040858"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f5a3a162f040858)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f5a3a162f040858)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f5a3a162f040858)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f5a3a162f040858)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f5a3a162f040858)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f5a3a162f040858)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f5a3a162f040858)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f5a3a162f040858)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f5a3a162f040858)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f5a3a162f040858)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f5a3a162f040858)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f5a3a162f040858)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f5a3a162f040858)]
    fn rust_2f5a3a162f040858(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f5a3a162f040858"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f5a3a162f040858(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F5A3A162F040858,
        GROUP_NAME,
        "count_rust_i_more_2f5a3a162f040858"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f5a3a162f040858)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f5a3a162f040858)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f5a3a162f040858)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f5a3a162f040858)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f5a3a162f040858)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f5a3a162f040858)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f5a3a162f040858)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f5a3a162f040858)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f5a3a162f040858)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f5a3a162f040858)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f5a3a162f040858)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f5a3a162f040858)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f5a3a162f040858)]
    fn reference_2f5a3a162f040858(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f5a3a162f040858"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_259b11fbabe26365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_259B11FBABE26365,
        GROUP_NAME,
        "count_rust_pattern_259b11fbabe26365"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_259b11fbabe26365)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_259b11fbabe26365)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_259b11fbabe26365)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_259b11fbabe26365)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_259b11fbabe26365)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_259b11fbabe26365)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_259b11fbabe26365)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_259b11fbabe26365)]
    #[bench::space_run(args = (8usize), setup = setup_rust_259b11fbabe26365)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_259b11fbabe26365)]
    #[bench::alternating(args = (10usize), setup = setup_rust_259b11fbabe26365)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_259b11fbabe26365)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_259b11fbabe26365)]
    fn rust_259b11fbabe26365(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_259b11fbabe26365"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_259b11fbabe26365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_259B11FBABE26365,
        GROUP_NAME,
        "count_rust_pattern_259b11fbabe26365"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_259b11fbabe26365)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_259b11fbabe26365)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_259b11fbabe26365)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_259b11fbabe26365)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_259b11fbabe26365)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_259b11fbabe26365)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_259b11fbabe26365)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_259b11fbabe26365)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_259b11fbabe26365)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_259b11fbabe26365)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_259b11fbabe26365)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_259b11fbabe26365)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_259b11fbabe26365)]
    fn reference_259b11fbabe26365(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_259b11fbabe26365"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_288ff79f097b11ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_288FF79F097B11EA,
        GROUP_NAME,
        "count_rust_pattern_288ff79f097b11ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_288ff79f097b11ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_288ff79f097b11ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_288ff79f097b11ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_288ff79f097b11ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_288ff79f097b11ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_288ff79f097b11ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_288ff79f097b11ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_288ff79f097b11ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_288ff79f097b11ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_288ff79f097b11ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_288ff79f097b11ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_288ff79f097b11ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_288ff79f097b11ea)]
    fn rust_288ff79f097b11ea(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_288ff79f097b11ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_288ff79f097b11ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_288FF79F097B11EA,
        GROUP_NAME,
        "count_rust_pattern_288ff79f097b11ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_288ff79f097b11ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_288ff79f097b11ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_288ff79f097b11ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_288ff79f097b11ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_288ff79f097b11ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_288ff79f097b11ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_288ff79f097b11ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_288ff79f097b11ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_288ff79f097b11ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_288ff79f097b11ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_288ff79f097b11ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_288ff79f097b11ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_288ff79f097b11ea)]
    fn reference_288ff79f097b11ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_288ff79f097b11ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31010c4420bc2685(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31010C4420BC2685,
        GROUP_NAME,
        "count_rust_pattern_31010c4420bc2685"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31010c4420bc2685)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31010c4420bc2685)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31010c4420bc2685)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31010c4420bc2685)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31010c4420bc2685)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31010c4420bc2685)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31010c4420bc2685)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31010c4420bc2685)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31010c4420bc2685)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31010c4420bc2685)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31010c4420bc2685)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31010c4420bc2685)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31010c4420bc2685)]
    fn rust_31010c4420bc2685(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31010c4420bc2685"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31010c4420bc2685(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31010C4420BC2685,
        GROUP_NAME,
        "count_rust_pattern_31010c4420bc2685"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31010c4420bc2685)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31010c4420bc2685)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31010c4420bc2685)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31010c4420bc2685)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31010c4420bc2685)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31010c4420bc2685)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31010c4420bc2685)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31010c4420bc2685)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31010c4420bc2685)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31010c4420bc2685)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31010c4420bc2685)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31010c4420bc2685)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31010c4420bc2685)]
    fn reference_31010c4420bc2685(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31010c4420bc2685"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6024d245f51f9952(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6024D245F51F9952,
        GROUP_NAME,
        "count_rust_i_x_0000_x_6024d245f51f9952"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6024d245f51f9952)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6024d245f51f9952)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6024d245f51f9952)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6024d245f51f9952)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6024d245f51f9952)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6024d245f51f9952)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6024d245f51f9952)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6024d245f51f9952)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6024d245f51f9952)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6024d245f51f9952)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6024d245f51f9952)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6024d245f51f9952)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6024d245f51f9952)]
    fn rust_6024d245f51f9952(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6024d245f51f9952"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6024d245f51f9952(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6024D245F51F9952,
        GROUP_NAME,
        "count_rust_i_x_0000_x_6024d245f51f9952"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6024d245f51f9952)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6024d245f51f9952)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6024d245f51f9952)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6024d245f51f9952)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6024d245f51f9952)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6024d245f51f9952)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6024d245f51f9952)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6024d245f51f9952)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6024d245f51f9952)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6024d245f51f9952)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6024d245f51f9952)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6024d245f51f9952)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6024d245f51f9952)]
    fn reference_6024d245f51f9952(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6024d245f51f9952"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70336777a553400f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70336777A553400F,
        GROUP_NAME,
        "count_rust_pattern_70336777a553400f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70336777a553400f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70336777a553400f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70336777a553400f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70336777a553400f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70336777a553400f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70336777a553400f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70336777a553400f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70336777a553400f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70336777a553400f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70336777a553400f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70336777a553400f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70336777a553400f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70336777a553400f)]
    fn rust_70336777a553400f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70336777a553400f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70336777a553400f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70336777A553400F,
        GROUP_NAME,
        "count_rust_pattern_70336777a553400f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70336777a553400f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70336777a553400f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70336777a553400f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70336777a553400f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70336777a553400f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70336777a553400f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70336777a553400f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70336777a553400f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70336777a553400f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70336777a553400f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70336777a553400f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70336777a553400f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70336777a553400f)]
    fn reference_70336777a553400f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70336777a553400f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96e560557d5c82ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96E560557D5C82AE,
        GROUP_NAME,
        "count_rust_pattern_96e560557d5c82ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96e560557d5c82ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96e560557d5c82ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96e560557d5c82ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96e560557d5c82ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96e560557d5c82ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96e560557d5c82ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96e560557d5c82ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96e560557d5c82ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96e560557d5c82ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96e560557d5c82ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96e560557d5c82ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96e560557d5c82ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96e560557d5c82ae)]
    fn rust_96e560557d5c82ae(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96e560557d5c82ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96e560557d5c82ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96E560557D5C82AE,
        GROUP_NAME,
        "count_rust_pattern_96e560557d5c82ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96e560557d5c82ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96e560557d5c82ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96e560557d5c82ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96e560557d5c82ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96e560557d5c82ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96e560557d5c82ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96e560557d5c82ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96e560557d5c82ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96e560557d5c82ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96e560557d5c82ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96e560557d5c82ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96e560557d5c82ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96e560557d5c82ae)]
    fn reference_96e560557d5c82ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96e560557d5c82ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ccc97c661649bcba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCC97C661649BCBA,
        GROUP_NAME,
        "count_rust_pattern_ccc97c661649bcba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ccc97c661649bcba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccc97c661649bcba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccc97c661649bcba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccc97c661649bcba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccc97c661649bcba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccc97c661649bcba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccc97c661649bcba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccc97c661649bcba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccc97c661649bcba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccc97c661649bcba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccc97c661649bcba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccc97c661649bcba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccc97c661649bcba)]
    fn rust_ccc97c661649bcba(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccc97c661649bcba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccc97c661649bcba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCC97C661649BCBA,
        GROUP_NAME,
        "count_rust_pattern_ccc97c661649bcba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccc97c661649bcba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccc97c661649bcba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccc97c661649bcba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccc97c661649bcba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccc97c661649bcba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccc97c661649bcba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccc97c661649bcba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccc97c661649bcba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccc97c661649bcba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccc97c661649bcba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccc97c661649bcba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccc97c661649bcba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccc97c661649bcba)]
    fn reference_ccc97c661649bcba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccc97c661649bcba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebe3242ffe3ab529(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EBE3242FFE3AB529,
        GROUP_NAME,
        "count_rust_pattern_ebe3242ffe3ab529"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ebe3242ffe3ab529)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebe3242ffe3ab529)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebe3242ffe3ab529)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebe3242ffe3ab529)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebe3242ffe3ab529)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebe3242ffe3ab529)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebe3242ffe3ab529)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebe3242ffe3ab529)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebe3242ffe3ab529)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebe3242ffe3ab529)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebe3242ffe3ab529)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebe3242ffe3ab529)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebe3242ffe3ab529)]
    fn rust_ebe3242ffe3ab529(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebe3242ffe3ab529"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebe3242ffe3ab529(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBE3242FFE3AB529,
        GROUP_NAME,
        "count_rust_pattern_ebe3242ffe3ab529"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebe3242ffe3ab529)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebe3242ffe3ab529)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebe3242ffe3ab529)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebe3242ffe3ab529)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebe3242ffe3ab529)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebe3242ffe3ab529)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebe3242ffe3ab529)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebe3242ffe3ab529)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebe3242ffe3ab529)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebe3242ffe3ab529)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebe3242ffe3ab529)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebe3242ffe3ab529)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebe3242ffe3ab529)]
    fn reference_ebe3242ffe3ab529(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebe3242ffe3ab529"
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
                criterion::BenchmarkId::new(RUST_E2263C2EA75F4AF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2263c2ea75f4af7(regime);
                    bencher.iter(|| rust_e2263c2ea75f4af7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2263C2EA75F4AF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2263c2ea75f4af7(regime);
                    bencher.iter(|| reference_e2263c2ea75f4af7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_576A9F67CE31DB21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_576a9f67ce31db21(regime);
                    bencher.iter(|| rust_576a9f67ce31db21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_576A9F67CE31DB21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_576a9f67ce31db21(regime);
                    bencher.iter(|| reference_576a9f67ce31db21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDAA7ED1AA6BEC18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ddaa7ed1aa6bec18(regime);
                    bencher.iter(|| rust_ddaa7ed1aa6bec18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDAA7ED1AA6BEC18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ddaa7ed1aa6bec18(regime);
                    bencher.iter(|| reference_ddaa7ed1aa6bec18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35B927D70CB329B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35b927d70cb329b7(regime);
                    bencher.iter(|| rust_35b927d70cb329b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35B927D70CB329B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35b927d70cb329b7(regime);
                    bencher.iter(|| reference_35b927d70cb329b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2783F540B1BCBC33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2783f540b1bcbc33(regime);
                    bencher.iter(|| rust_2783f540b1bcbc33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2783F540B1BCBC33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2783f540b1bcbc33(regime);
                    bencher.iter(|| reference_2783f540b1bcbc33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87E373CB3488672F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87e373cb3488672f(regime);
                    bencher.iter(|| rust_87e373cb3488672f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87E373CB3488672F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87e373cb3488672f(regime);
                    bencher.iter(|| reference_87e373cb3488672f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D86FC1BB2668EC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d86fc1bb2668ec0(regime);
                    bencher.iter(|| rust_5d86fc1bb2668ec0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D86FC1BB2668EC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d86fc1bb2668ec0(regime);
                    bencher.iter(|| reference_5d86fc1bb2668ec0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9EA394D7323E0118.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ea394d7323e0118(regime);
                    bencher.iter(|| rust_9ea394d7323e0118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9EA394D7323E0118.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ea394d7323e0118(regime);
                    bencher.iter(|| reference_9ea394d7323e0118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F5A3A162F040858.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f5a3a162f040858(regime);
                    bencher.iter(|| rust_2f5a3a162f040858(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F5A3A162F040858.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f5a3a162f040858(regime);
                    bencher.iter(|| reference_2f5a3a162f040858(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_259B11FBABE26365.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_259b11fbabe26365(regime);
                    bencher.iter(|| rust_259b11fbabe26365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_259B11FBABE26365.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_259b11fbabe26365(regime);
                    bencher.iter(|| reference_259b11fbabe26365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_288FF79F097B11EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_288ff79f097b11ea(regime);
                    bencher.iter(|| rust_288ff79f097b11ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_288FF79F097B11EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_288ff79f097b11ea(regime);
                    bencher.iter(|| reference_288ff79f097b11ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31010C4420BC2685.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31010c4420bc2685(regime);
                    bencher.iter(|| rust_31010c4420bc2685(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31010C4420BC2685.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31010c4420bc2685(regime);
                    bencher.iter(|| reference_31010c4420bc2685(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6024D245F51F9952.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6024d245f51f9952(regime);
                    bencher.iter(|| rust_6024d245f51f9952(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6024D245F51F9952.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6024d245f51f9952(regime);
                    bencher.iter(|| reference_6024d245f51f9952(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70336777A553400F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70336777a553400f(regime);
                    bencher.iter(|| rust_70336777a553400f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70336777A553400F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70336777a553400f(regime);
                    bencher.iter(|| reference_70336777a553400f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96E560557D5C82AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96e560557d5c82ae(regime);
                    bencher.iter(|| rust_96e560557d5c82ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96E560557D5C82AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96e560557d5c82ae(regime);
                    bencher.iter(|| reference_96e560557d5c82ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCC97C661649BCBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccc97c661649bcba(regime);
                    bencher.iter(|| rust_ccc97c661649bcba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCC97C661649BCBA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccc97c661649bcba(regime);
                    bencher.iter(|| reference_ccc97c661649bcba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBE3242FFE3AB529.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebe3242ffe3ab529(regime);
                    bencher.iter(|| rust_ebe3242ffe3ab529(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBE3242FFE3AB529.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebe3242ffe3ab529(regime);
                    bencher.iter(|| reference_ebe3242ffe3ab529(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_E2263C2EA75F4AF7 , REFERENCE_E2263C2EA75F4AF7 , RUST_576A9F67CE31DB21 , REFERENCE_576A9F67CE31DB21 , RUST_DDAA7ED1AA6BEC18 , REFERENCE_DDAA7ED1AA6BEC18 , RUST_35B927D70CB329B7 , REFERENCE_35B927D70CB329B7 , RUST_2783F540B1BCBC33 , REFERENCE_2783F540B1BCBC33 , RUST_87E373CB3488672F , REFERENCE_87E373CB3488672F , RUST_5D86FC1BB2668EC0 , REFERENCE_5D86FC1BB2668EC0 , RUST_9EA394D7323E0118 , REFERENCE_9EA394D7323E0118 , RUST_2F5A3A162F040858 , REFERENCE_2F5A3A162F040858 , RUST_259B11FBABE26365 , REFERENCE_259B11FBABE26365 , RUST_288FF79F097B11EA , REFERENCE_288FF79F097B11EA , RUST_31010C4420BC2685 , REFERENCE_31010C4420BC2685 , RUST_6024D245F51F9952 , REFERENCE_6024D245F51F9952 , RUST_70336777A553400F , REFERENCE_70336777A553400F , RUST_96E560557D5C82AE , REFERENCE_96E560557D5C82AE , RUST_CCC97C661649BCBA , REFERENCE_CCC97C661649BCBA , RUST_EBE3242FFE3AB529 , REFERENCE_EBE3242FFE3AB529] , } , } ,);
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
