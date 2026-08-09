//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_atomic_000";
regexity::regex!(
    Native0,
    "\"([^\"\\\\]*(?>(?:\\\\.[^\"\\\\]*))*)\"|'([^'\\\\]*(?>(?:\\\\.[^'\\\\]*))*)'",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "(?>[^()\\\\]+)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "@(style)(\\( ( (?>[^()]+) | (?2) )* \\))",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "@(class)(\\( ( (?>[^()]+) | (?2) )* \\))",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "\\B@(@?\\w+(?:::\\w+)?)([ \\t]*)(\\( ( (?>[^()]+) | (?3) )* \\))?",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "\\s*(?>([^\\s\\\\\"]+|\"([^\"]*)\"|'([^']*)')|(\\S))(\\s|\\z)?",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "^(!?)(\\[(?:[^\\[\\]]++|(?2))*+\\])\\(<([^<>\\r\\n]*)>",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "^(?>(\\#.*?\\n))+", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "^(?>.+/)*?(\\d{2,4}-\\d{1,2}-\\d{1,2})-([^/]*)(\\.[^.]+)$",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
static ENTRIES: [support::Entry; 9usize] = [
    support::Entry {
        local: 0usize,
        index: 268usize,
        id: "746490b35ca603a3",
        pattern: "\"([^\"\\\\]*(?>(?:\\\\.[^\"\\\\]*))*)\"|'([^'\\\\]*(?>(?:\\\\.[^'\\\\]*))*)'",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/ExpressionLanguage/Lexer.php",
        dialect: "pcre",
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
            "regex parse error:\n    \"([^\"\\\\]*(?>(?:\\\\.[^\"\\\\]*))*)\"|'([^'\\\\]*(?>(?:\\\\.[^'\\\\]*))*)'\n               ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 1390usize,
        id: "0737534311f17333",
        pattern: "(?>[^()\\\\]+)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/ValuesAndExpressions/RequireInterpolationOfMetachars.pm",
        dialect: "pcre",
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
            "regex parse error:\n    (?>[^()\\\\]+)\n      ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 4539usize,
        id: "47b7af910b33c24e",
        pattern: "@(style)(\\( ( (?>[^()]+) | (?2) )* \\))",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/View/Compilers/ComponentTagCompiler.php",
        dialect: "pcre",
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
            "regex parse error:\n    @(style)(\\( ( (?>[^()]+) | (?2) )* \\))\n                    ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 4534usize,
        id: "fb2723d616bc0319",
        pattern: "@(class)(\\( ( (?>[^()]+) | (?2) )* \\))",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/View/Compilers/ComponentTagCompiler.php",
        dialect: "pcre",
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
            "regex parse error:\n    @(class)(\\( ( (?>[^()]+) | (?2) )* \\))\n                    ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 7273usize,
        id: "59fd9d44f3669e90",
        pattern: "\\B@(@?\\w+(?:::\\w+)?)([ \\t]*)(\\( ( (?>[^()]+) | (?3) )* \\))?",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Foundation/Exceptions/Renderer/Mappers/BladeMapper.php",
        dialect: "pcre",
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
            "regex parse error:\n    \\B@(@?\\w+(?:::\\w+)?)([ \\t]*)(\\( ( (?>[^()]+) | (?3) )* \\))?\n                                        ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 8188usize,
        id: "f020e85d4762aefb",
        pattern: "\\s*(?>([^\\s\\\\\"]+|\"([^\"]*)\"|'([^']*)')|(\\S))(\\s|\\z)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/chef-config/lib/chef-config/path_helper.rb",
        dialect: "pcre",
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
            "regex parse error:\n    \\s*(?>([^\\s\\\\\"]+|\"([^\"]*)\"|'([^']*)')|(\\S))(\\s|\\z)?\n         ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 8734usize,
        id: "51400f38d2041c39",
        pattern: "^(!?)(\\[(?:[^\\[\\]]++|(?2))*+\\])\\(<([^<>\\r\\n]*)>",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Markdown/ParsedownGravTrait.php",
        dialect: "pcre",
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
            "regex parse error:\n    ^(!?)(\\[(?:[^\\[\\]]++|(?2))*+\\])\\(<([^<>\\r\\n]*)>\n                           ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 9469usize,
        id: "d3d77b4a523ba235",
        pattern: "^(?>(\\#.*?\\n))+",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Yaml/Parser.php",
        dialect: "pcre",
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
            "regex parse error:\n    ^(?>(\\#.*?\\n))+\n       ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 9470usize,
        id: "338b07f8a03a063a",
        pattern: "^(?>.+/)*?(\\d{2,4}-\\d{1,2}-\\d{1,2})-([^/]*)(\\.[^.]+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/lib/jekyll/document.rb",
        dialect: "pcre",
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
            "regex parse error:\n    ^(?>.+/)*?(\\d{2,4}-\\d{1,2}-\\d{1,2})-([^/]*)(\\.[^.]+)$\n       ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_746490b35ca603a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_746490B35CA603A3,
        GROUP_NAME,
        "count_pcre_pattern_746490b35ca603a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_746490b35ca603a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_746490b35ca603a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_746490b35ca603a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_746490b35ca603a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_746490b35ca603a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_746490b35ca603a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_746490b35ca603a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_746490b35ca603a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_746490b35ca603a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_746490b35ca603a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_746490b35ca603a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_746490b35ca603a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_746490b35ca603a3)]
    fn native_746490b35ca603a3(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_746490b35ca603a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0737534311f17333(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0737534311F17333,
        GROUP_NAME,
        "count_pcre_pattern_0737534311f17333"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0737534311f17333)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0737534311f17333)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0737534311f17333)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0737534311f17333)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0737534311f17333)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0737534311f17333)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0737534311f17333)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0737534311f17333)]
    #[bench::space_run(args = (8usize), setup = setup_native_0737534311f17333)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0737534311f17333)]
    #[bench::alternating(args = (10usize), setup = setup_native_0737534311f17333)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0737534311f17333)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0737534311f17333)]
    fn native_0737534311f17333(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0737534311f17333"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47b7af910b33c24e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47B7AF910B33C24E,
        GROUP_NAME,
        "count_pcre_style_2_47b7af910b33c24e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47b7af910b33c24e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47b7af910b33c24e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47b7af910b33c24e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47b7af910b33c24e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47b7af910b33c24e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47b7af910b33c24e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47b7af910b33c24e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47b7af910b33c24e)]
    #[bench::space_run(args = (8usize), setup = setup_native_47b7af910b33c24e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47b7af910b33c24e)]
    #[bench::alternating(args = (10usize), setup = setup_native_47b7af910b33c24e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47b7af910b33c24e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47b7af910b33c24e)]
    fn native_47b7af910b33c24e(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47b7af910b33c24e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb2723d616bc0319(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB2723D616BC0319,
        GROUP_NAME,
        "count_pcre_class_2_fb2723d616bc0319"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb2723d616bc0319)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb2723d616bc0319)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb2723d616bc0319)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb2723d616bc0319)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb2723d616bc0319)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb2723d616bc0319)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb2723d616bc0319)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb2723d616bc0319)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb2723d616bc0319)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb2723d616bc0319)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb2723d616bc0319)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb2723d616bc0319)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb2723d616bc0319)]
    fn native_fb2723d616bc0319(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb2723d616bc0319"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59fd9d44f3669e90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59FD9D44F3669E90,
        GROUP_NAME,
        "count_pcre_b_w_w_t_59fd9d44f3669e90"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59fd9d44f3669e90)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59fd9d44f3669e90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59fd9d44f3669e90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59fd9d44f3669e90)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59fd9d44f3669e90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59fd9d44f3669e90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59fd9d44f3669e90)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59fd9d44f3669e90)]
    #[bench::space_run(args = (8usize), setup = setup_native_59fd9d44f3669e90)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59fd9d44f3669e90)]
    #[bench::alternating(args = (10usize), setup = setup_native_59fd9d44f3669e90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59fd9d44f3669e90)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59fd9d44f3669e90)]
    fn native_59fd9d44f3669e90(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59fd9d44f3669e90"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f020e85d4762aefb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F020E85D4762AEFB,
        GROUP_NAME,
        "count_pcre_s_s_s_s_f020e85d4762aefb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f020e85d4762aefb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f020e85d4762aefb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f020e85d4762aefb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f020e85d4762aefb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f020e85d4762aefb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f020e85d4762aefb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f020e85d4762aefb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f020e85d4762aefb)]
    #[bench::space_run(args = (8usize), setup = setup_native_f020e85d4762aefb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f020e85d4762aefb)]
    #[bench::alternating(args = (10usize), setup = setup_native_f020e85d4762aefb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f020e85d4762aefb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f020e85d4762aefb)]
    fn native_f020e85d4762aefb(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f020e85d4762aefb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_51400f38d2041c39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_51400F38D2041C39,
        GROUP_NAME,
        "count_pcre_2_r_n_51400f38d2041c39"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_51400f38d2041c39)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_51400f38d2041c39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_51400f38d2041c39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_51400f38d2041c39)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_51400f38d2041c39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_51400f38d2041c39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_51400f38d2041c39)]
    #[bench::zero_run(args = (7usize), setup = setup_native_51400f38d2041c39)]
    #[bench::space_run(args = (8usize), setup = setup_native_51400f38d2041c39)]
    #[bench::newline_run(args = (9usize), setup = setup_native_51400f38d2041c39)]
    #[bench::alternating(args = (10usize), setup = setup_native_51400f38d2041c39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_51400f38d2041c39)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_51400f38d2041c39)]
    fn native_51400f38d2041c39(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_51400f38d2041c39"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3d77b4a523ba235(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D3D77B4A523BA235, GROUP_NAME, "count_pcre_n_d3d77b4a523ba235")]
    #[bench::empty(args = (0usize), setup = setup_native_d3d77b4a523ba235)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3d77b4a523ba235)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3d77b4a523ba235)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3d77b4a523ba235)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3d77b4a523ba235)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3d77b4a523ba235)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3d77b4a523ba235)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3d77b4a523ba235)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3d77b4a523ba235)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3d77b4a523ba235)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3d77b4a523ba235)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3d77b4a523ba235)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3d77b4a523ba235)]
    fn native_d3d77b4a523ba235(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3d77b4a523ba235"
        );
        std::hint::black_box(result)
    }
    fn setup_native_338b07f8a03a063a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_338B07F8A03A063A,
        GROUP_NAME,
        "count_pcre_d_2_4_d_338b07f8a03a063a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_338b07f8a03a063a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_338b07f8a03a063a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_338b07f8a03a063a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_338b07f8a03a063a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_338b07f8a03a063a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_338b07f8a03a063a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_338b07f8a03a063a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_338b07f8a03a063a)]
    #[bench::space_run(args = (8usize), setup = setup_native_338b07f8a03a063a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_338b07f8a03a063a)]
    #[bench::alternating(args = (10usize), setup = setup_native_338b07f8a03a063a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_338b07f8a03a063a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_338b07f8a03a063a)]
    fn native_338b07f8a03a063a(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_338b07f8a03a063a"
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
                criterion::BenchmarkId::new(NATIVE_746490B35CA603A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_746490b35ca603a3(regime);
                    bencher.iter(|| native_746490b35ca603a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0737534311F17333.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0737534311f17333(regime);
                    bencher.iter(|| native_0737534311f17333(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47B7AF910B33C24E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47b7af910b33c24e(regime);
                    bencher.iter(|| native_47b7af910b33c24e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB2723D616BC0319.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb2723d616bc0319(regime);
                    bencher.iter(|| native_fb2723d616bc0319(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59FD9D44F3669E90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59fd9d44f3669e90(regime);
                    bencher.iter(|| native_59fd9d44f3669e90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F020E85D4762AEFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f020e85d4762aefb(regime);
                    bencher.iter(|| native_f020e85d4762aefb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_51400F38D2041C39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_51400f38d2041c39(regime);
                    bencher.iter(|| native_51400f38d2041c39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3D77B4A523BA235.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3d77b4a523ba235(regime);
                    bencher.iter(|| native_d3d77b4a523ba235(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_338B07F8A03A063A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_338b07f8a03a063a(regime);
                    bencher.iter(|| native_338b07f8a03a063a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_746490B35CA603A3 , NATIVE_0737534311F17333 , NATIVE_47B7AF910B33C24E , NATIVE_FB2723D616BC0319 , NATIVE_59FD9D44F3669E90 , NATIVE_F020E85D4762AEFB , NATIVE_51400F38D2041C39 , NATIVE_D3D77B4A523BA235 , NATIVE_338B07F8A03A063A] , } , } ,);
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
