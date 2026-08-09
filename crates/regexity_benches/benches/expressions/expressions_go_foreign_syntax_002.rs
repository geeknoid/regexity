//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_foreign_syntax_002";
regexity::regex!(Native0, "{file\\.([\\w-]*)}", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "{path\\.([\\w-]*)}", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "{file_match\\.([\\w-]*)}", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "{{([a-z0-9_]+)}}", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "{{.*?}}", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "{{.+?}}", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "{{[%,<][^\\/]", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "{{\\s*(templates\\.Inner\\b|inner\\b)",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "{{\\s*\\.(.*?)\\s*}}", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "{{__hugo_ctx( pid=\\d+)?/?}}\\n?", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "{{decrypt\\(.*\\)}}", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "{{encrypt\\(.*\\)}}", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "{{token}}", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "{{logoutRedirectURL}}", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
static ENTRIES: [support::Entry; 14usize] = [
    support::Entry {
        local: 0usize,
        index: 13950usize,
        id: "e4e76abd928cc9f8",
        pattern: "{file\\.([\\w-]*)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddyconfig/httpcaddyfile/shorthands.go",
        dialect: "go",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {file\\.([\\w-]*)}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 13955usize,
        id: "f34cf60fcba057b3",
        pattern: "{path\\.([\\w-]*)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddyconfig/httpcaddyfile/shorthands.go",
        dialect: "go",
        native: Some(native_count_1),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {path\\.([\\w-]*)}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 13951usize,
        id: "bb0aeff99e5b663a",
        pattern: "{file_match\\.([\\w-]*)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddyconfig/httpcaddyfile/shorthands.go",
        dialect: "go",
        native: Some(native_count_2),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {file_match\\.([\\w-]*)}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 13961usize,
        id: "df7d3fa856df76ea",
        pattern: "{{([a-z0-9_]+)}}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/templates/preprocessors.go",
        dialect: "go",
        native: Some(native_count_3),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{([a-z0-9_]+)}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 13962usize,
        id: "7f6838da904937c6",
        pattern: "{{.*?}}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/internalshared/configutil/listener.go",
        dialect: "go",
        native: Some(native_count_4),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{.*?}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 13963usize,
        id: "554434d43079e48b",
        pattern: "{{.+?}}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/builtin/logical/ssh/path_issue_sign.go",
        dialect: "go",
        native: Some(native_count_5),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{.+?}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 13964usize,
        id: "f8461fb1f0f658f1",
        pattern: "{{[%,<][^\\/]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/parser/pageparser/pageparser.go",
        dialect: "go",
        native: Some(native_count_6),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{[%,<][^\\/]\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 13967usize,
        id: "1608bc055dd87f46",
        pattern: "{{\\s*(templates\\.Inner\\b|inner\\b)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/tpl/tplimpl/templatetransform.go",
        dialect: "go",
        native: Some(native_count_7),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{\\s*(templates\\.Inner\\b|inner\\b)\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 16000usize,
        id: "56816e8deac9f6b5",
        pattern: "{{\\s*\\.(.*?)\\s*}}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wundergraph/graphql-go-tools/blob/4dd037cb3ffd3d95193c42931ff0761f8a223961/v2/pkg/engine/plan/visitor.go#L1071",
        dialect: "go",
        native: Some(native_count_8),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{\\s*\\.(.*?)\\s*}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 13972usize,
        id: "548ec226c879d98e",
        pattern: "{{__hugo_ctx( pid=\\d+)?/?}}\\n?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/markup/goldmark/hugocontext/hugocontext.go",
        dialect: "go",
        native: Some(native_count_9),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{__hugo_ctx( pid=\\d+)?/?}}\\n?\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 13975usize,
        id: "ac86aa842cc0f5b9",
        pattern: "{{decrypt\\(.*\\)}}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/internalshared/configutil/encrypt_decrypt.go",
        dialect: "go",
        native: Some(native_count_10),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{decrypt\\(.*\\)}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 13976usize,
        id: "fb1f5c43c6ccc615",
        pattern: "{{encrypt\\(.*\\)}}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/internalshared/configutil/encrypt_decrypt.go",
        dialect: "go",
        native: Some(native_count_11),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{encrypt\\(.*\\)}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 13980usize,
        id: "2f9ab84e76986d1e",
        pattern: "{{token}}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/logout/logout.go",
        dialect: "go",
        native: Some(native_count_12),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{token}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 13977usize,
        id: "d66330083b55b470",
        pattern: "{{logoutRedirectURL}}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/logout/logout.go",
        dialect: "go",
        native: Some(native_count_13),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{logoutRedirectURL}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_e4e76abd928cc9f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4E76ABD928CC9F8,
        GROUP_NAME,
        "count_go_file_w_e4e76abd928cc9f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4e76abd928cc9f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4e76abd928cc9f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4e76abd928cc9f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4e76abd928cc9f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4e76abd928cc9f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4e76abd928cc9f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4e76abd928cc9f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4e76abd928cc9f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4e76abd928cc9f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4e76abd928cc9f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4e76abd928cc9f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4e76abd928cc9f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4e76abd928cc9f8)]
    fn native_e4e76abd928cc9f8(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4e76abd928cc9f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f34cf60fcba057b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F34CF60FCBA057B3,
        GROUP_NAME,
        "count_go_path_w_f34cf60fcba057b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f34cf60fcba057b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f34cf60fcba057b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f34cf60fcba057b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f34cf60fcba057b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f34cf60fcba057b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f34cf60fcba057b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f34cf60fcba057b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f34cf60fcba057b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_f34cf60fcba057b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f34cf60fcba057b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_f34cf60fcba057b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f34cf60fcba057b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f34cf60fcba057b3)]
    fn native_f34cf60fcba057b3(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f34cf60fcba057b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb0aeff99e5b663a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB0AEFF99E5B663A,
        GROUP_NAME,
        "count_go_file_match_w_bb0aeff99e5b663a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb0aeff99e5b663a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb0aeff99e5b663a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb0aeff99e5b663a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb0aeff99e5b663a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb0aeff99e5b663a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb0aeff99e5b663a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb0aeff99e5b663a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb0aeff99e5b663a)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb0aeff99e5b663a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb0aeff99e5b663a)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb0aeff99e5b663a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb0aeff99e5b663a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb0aeff99e5b663a)]
    fn native_bb0aeff99e5b663a(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb0aeff99e5b663a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df7d3fa856df76ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF7D3FA856DF76EA,
        GROUP_NAME,
        "count_go_a_z0_9_df7d3fa856df76ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df7d3fa856df76ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df7d3fa856df76ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df7d3fa856df76ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df7d3fa856df76ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df7d3fa856df76ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df7d3fa856df76ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df7d3fa856df76ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df7d3fa856df76ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_df7d3fa856df76ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df7d3fa856df76ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_df7d3fa856df76ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df7d3fa856df76ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df7d3fa856df76ea)]
    fn native_df7d3fa856df76ea(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df7d3fa856df76ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f6838da904937c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F6838DA904937C6,
        GROUP_NAME,
        "count_go_pattern_7f6838da904937c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f6838da904937c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f6838da904937c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f6838da904937c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f6838da904937c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f6838da904937c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f6838da904937c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f6838da904937c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f6838da904937c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f6838da904937c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f6838da904937c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f6838da904937c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f6838da904937c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f6838da904937c6)]
    fn native_7f6838da904937c6(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f6838da904937c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_554434d43079e48b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_554434D43079E48B,
        GROUP_NAME,
        "count_go_pattern_554434d43079e48b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_554434d43079e48b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_554434d43079e48b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_554434d43079e48b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_554434d43079e48b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_554434d43079e48b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_554434d43079e48b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_554434d43079e48b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_554434d43079e48b)]
    #[bench::space_run(args = (8usize), setup = setup_native_554434d43079e48b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_554434d43079e48b)]
    #[bench::alternating(args = (10usize), setup = setup_native_554434d43079e48b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_554434d43079e48b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_554434d43079e48b)]
    fn native_554434d43079e48b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_554434d43079e48b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8461fb1f0f658f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8461FB1F0F658F1,
        GROUP_NAME,
        "count_go_pattern_f8461fb1f0f658f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8461fb1f0f658f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8461fb1f0f658f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8461fb1f0f658f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8461fb1f0f658f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8461fb1f0f658f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8461fb1f0f658f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8461fb1f0f658f1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8461fb1f0f658f1)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8461fb1f0f658f1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8461fb1f0f658f1)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8461fb1f0f658f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8461fb1f0f658f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8461fb1f0f658f1)]
    fn native_f8461fb1f0f658f1(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8461fb1f0f658f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1608bc055dd87f46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1608BC055DD87F46,
        GROUP_NAME,
        "count_go_s_templates_inner_b_1608bc055dd87f46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1608bc055dd87f46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1608bc055dd87f46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1608bc055dd87f46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1608bc055dd87f46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1608bc055dd87f46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1608bc055dd87f46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1608bc055dd87f46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1608bc055dd87f46)]
    #[bench::space_run(args = (8usize), setup = setup_native_1608bc055dd87f46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1608bc055dd87f46)]
    #[bench::alternating(args = (10usize), setup = setup_native_1608bc055dd87f46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1608bc055dd87f46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1608bc055dd87f46)]
    fn native_1608bc055dd87f46(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1608bc055dd87f46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56816e8deac9f6b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_56816E8DEAC9F6B5, GROUP_NAME, "count_go_s_s_56816e8deac9f6b5")]
    #[bench::empty(args = (0usize), setup = setup_native_56816e8deac9f6b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56816e8deac9f6b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56816e8deac9f6b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56816e8deac9f6b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56816e8deac9f6b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56816e8deac9f6b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56816e8deac9f6b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56816e8deac9f6b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_56816e8deac9f6b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56816e8deac9f6b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_56816e8deac9f6b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56816e8deac9f6b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56816e8deac9f6b5)]
    fn native_56816e8deac9f6b5(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56816e8deac9f6b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_548ec226c879d98e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_548EC226C879D98E,
        GROUP_NAME,
        "count_go_hugo_ctx_pid_d_548ec226c879d98e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_548ec226c879d98e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_548ec226c879d98e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_548ec226c879d98e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_548ec226c879d98e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_548ec226c879d98e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_548ec226c879d98e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_548ec226c879d98e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_548ec226c879d98e)]
    #[bench::space_run(args = (8usize), setup = setup_native_548ec226c879d98e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_548ec226c879d98e)]
    #[bench::alternating(args = (10usize), setup = setup_native_548ec226c879d98e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_548ec226c879d98e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_548ec226c879d98e)]
    fn native_548ec226c879d98e(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_548ec226c879d98e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac86aa842cc0f5b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC86AA842CC0F5B9,
        GROUP_NAME,
        "count_go_decrypt_ac86aa842cc0f5b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac86aa842cc0f5b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac86aa842cc0f5b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac86aa842cc0f5b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac86aa842cc0f5b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac86aa842cc0f5b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac86aa842cc0f5b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac86aa842cc0f5b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac86aa842cc0f5b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac86aa842cc0f5b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac86aa842cc0f5b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac86aa842cc0f5b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac86aa842cc0f5b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac86aa842cc0f5b9)]
    fn native_ac86aa842cc0f5b9(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac86aa842cc0f5b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb1f5c43c6ccc615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB1F5C43C6CCC615,
        GROUP_NAME,
        "count_go_encrypt_fb1f5c43c6ccc615"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb1f5c43c6ccc615)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb1f5c43c6ccc615)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb1f5c43c6ccc615)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb1f5c43c6ccc615)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb1f5c43c6ccc615)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb1f5c43c6ccc615)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb1f5c43c6ccc615)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb1f5c43c6ccc615)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb1f5c43c6ccc615)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb1f5c43c6ccc615)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb1f5c43c6ccc615)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb1f5c43c6ccc615)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb1f5c43c6ccc615)]
    fn native_fb1f5c43c6ccc615(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb1f5c43c6ccc615"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f9ab84e76986d1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2F9AB84E76986D1E, GROUP_NAME, "count_go_token_2f9ab84e76986d1e")]
    #[bench::empty(args = (0usize), setup = setup_native_2f9ab84e76986d1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f9ab84e76986d1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f9ab84e76986d1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f9ab84e76986d1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f9ab84e76986d1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f9ab84e76986d1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f9ab84e76986d1e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f9ab84e76986d1e)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f9ab84e76986d1e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f9ab84e76986d1e)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f9ab84e76986d1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f9ab84e76986d1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f9ab84e76986d1e)]
    fn native_2f9ab84e76986d1e(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f9ab84e76986d1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d66330083b55b470(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D66330083B55B470,
        GROUP_NAME,
        "count_go_logoutredirecturl_d66330083b55b470"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d66330083b55b470)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d66330083b55b470)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d66330083b55b470)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d66330083b55b470)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d66330083b55b470)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d66330083b55b470)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d66330083b55b470)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d66330083b55b470)]
    #[bench::space_run(args = (8usize), setup = setup_native_d66330083b55b470)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d66330083b55b470)]
    #[bench::alternating(args = (10usize), setup = setup_native_d66330083b55b470)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d66330083b55b470)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d66330083b55b470)]
    fn native_d66330083b55b470(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d66330083b55b470"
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
                criterion::BenchmarkId::new(NATIVE_E4E76ABD928CC9F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4e76abd928cc9f8(regime);
                    bencher.iter(|| native_e4e76abd928cc9f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F34CF60FCBA057B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f34cf60fcba057b3(regime);
                    bencher.iter(|| native_f34cf60fcba057b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB0AEFF99E5B663A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb0aeff99e5b663a(regime);
                    bencher.iter(|| native_bb0aeff99e5b663a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF7D3FA856DF76EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df7d3fa856df76ea(regime);
                    bencher.iter(|| native_df7d3fa856df76ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F6838DA904937C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f6838da904937c6(regime);
                    bencher.iter(|| native_7f6838da904937c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_554434D43079E48B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_554434d43079e48b(regime);
                    bencher.iter(|| native_554434d43079e48b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8461FB1F0F658F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8461fb1f0f658f1(regime);
                    bencher.iter(|| native_f8461fb1f0f658f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1608BC055DD87F46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1608bc055dd87f46(regime);
                    bencher.iter(|| native_1608bc055dd87f46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56816E8DEAC9F6B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56816e8deac9f6b5(regime);
                    bencher.iter(|| native_56816e8deac9f6b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_548EC226C879D98E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_548ec226c879d98e(regime);
                    bencher.iter(|| native_548ec226c879d98e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC86AA842CC0F5B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac86aa842cc0f5b9(regime);
                    bencher.iter(|| native_ac86aa842cc0f5b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB1F5C43C6CCC615.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb1f5c43c6ccc615(regime);
                    bencher.iter(|| native_fb1f5c43c6ccc615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F9AB84E76986D1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f9ab84e76986d1e(regime);
                    bencher.iter(|| native_2f9ab84e76986d1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D66330083B55B470.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d66330083b55b470(regime);
                    bencher.iter(|| native_d66330083b55b470(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E4E76ABD928CC9F8 , NATIVE_F34CF60FCBA057B3 , NATIVE_BB0AEFF99E5B663A , NATIVE_DF7D3FA856DF76EA , NATIVE_7F6838DA904937C6 , NATIVE_554434D43079E48B , NATIVE_F8461FB1F0F658F1 , NATIVE_1608BC055DD87F46 , NATIVE_56816E8DEAC9F6B5 , NATIVE_548EC226C879D98E , NATIVE_AC86AA842CC0F5B9 , NATIVE_FB1F5C43C6CCC615 , NATIVE_2F9AB84E76986D1E , NATIVE_D66330083B55B470] , } , } ,);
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
