//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_assertion_ascii_anchored_000";
regexity::regex!(Native0, "^<!\\[CDATA\\[", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^<!\\[CDATA\\[", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^<[?]", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^<[?]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\[ERROR\\]", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\[ERROR\\]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^\\[WARNING\\]", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^\\[WARNING\\]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^equals$", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^equals$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^serialVersionUID$", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^serialVersionUID$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\bjava\\.lang\\.", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\bjava\\.lang\\.", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\bMODULE\\b", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\bMODULE\\b", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\.class$", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\.class$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\.java$", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\.java$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "spotbugs\\.jar$", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "spotbugs\\.jar$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\.xml$", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\.xml$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
static ENTRIES: [support::Entry; 12usize] = [
    support::Entry {
        local: 0usize,
        index: 10558usize,
        id: "6e9089ba6338ab05",
        pattern: "^<!\\[CDATA\\[",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.internal.md/share/classes/jdk/internal/org/commonmark/internal/HtmlBlockParser.java",
        dialect: "java",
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
        index: 10578usize,
        id: "85f7ae1513036a04",
        pattern: "^<[?]",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.internal.md/share/classes/jdk/internal/org/commonmark/internal/HtmlBlockParser.java",
        dialect: "java",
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
        index: 11914usize,
        id: "d2dee25e82370d65",
        pattern: "^\\[ERROR\\]",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/tasks/_maven/MavenErrorNote.java",
        dialect: "java",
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
        index: 11915usize,
        id: "d82b133a39cd55d3",
        pattern: "^\\[WARNING\\]",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/tasks/_maven/MavenWarningNote.java",
        dialect: "java",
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
        index: 12490usize,
        id: "485ed46fb1d46a94",
        pattern: "^equals$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/coding/ReturnCountCheck.java",
        dialect: "java",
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
        index: 12843usize,
        id: "fde7cb66a88316bd",
        pattern: "^serialVersionUID$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/design/VisibilityModifierCheck.java",
        dialect: "java",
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
        index: 7925usize,
        id: "13f157b94a87c35b",
        pattern: "\\bjava\\.lang\\.",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/cql3/functions/UDFDataType.java",
        dialect: "java",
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
        index: 7787usize,
        id: "e423427022978ba9",
        pattern: "\\bMODULE\\b",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.compiler/share/classes/javax/tools/StandardLocation.java",
        dialect: "java",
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
        index: 6714usize,
        id: "03b79862ce30148f",
        pattern: "\\.class$",
        engine: "Java Pattern",
        url: "https://github.com/apache/ant/blob/c5992c16cd55ced71857a1975c9cbbf6fe362c57/src/main/org/apache/tools/ant/taskdefs/optional/Javah.java",
        dialect: "java",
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
        index: 6734usize,
        id: "063b2003649d4841",
        pattern: "\\.java$",
        engine: "Java Pattern",
        url: "https://github.com/apache/ant/blob/c5992c16cd55ced71857a1975c9cbbf6fe362c57/src/main/org/apache/tools/ant/taskdefs/optional/ejb/BorlandDeploymentTool.java",
        dialect: "java",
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
        index: 13757usize,
        id: "b0b7c2b222356a07",
        pattern: "spotbugs\\.jar$",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/DetectorFactoryCollection.java",
        dialect: "java",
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
        index: 6788usize,
        id: "b13b2864a9991bd8",
        pattern: "\\.xml$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/site/SearchIndexGenerator.java",
        dialect: "java",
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
];
mod measurements {
    use super::*;
    fn setup_rust_6e9089ba6338ab05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6E9089BA6338AB05, GROUP_NAME, "count_rust_cdata_6e9089ba6338ab05")]
    #[bench::empty(args = (0usize), setup = setup_rust_6e9089ba6338ab05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e9089ba6338ab05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e9089ba6338ab05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e9089ba6338ab05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e9089ba6338ab05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e9089ba6338ab05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e9089ba6338ab05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e9089ba6338ab05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e9089ba6338ab05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e9089ba6338ab05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e9089ba6338ab05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e9089ba6338ab05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e9089ba6338ab05)]
    fn rust_6e9089ba6338ab05(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e9089ba6338ab05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e9089ba6338ab05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E9089BA6338AB05,
        GROUP_NAME,
        "count_rust_cdata_6e9089ba6338ab05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e9089ba6338ab05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e9089ba6338ab05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e9089ba6338ab05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e9089ba6338ab05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e9089ba6338ab05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e9089ba6338ab05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e9089ba6338ab05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e9089ba6338ab05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e9089ba6338ab05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e9089ba6338ab05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e9089ba6338ab05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e9089ba6338ab05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e9089ba6338ab05)]
    fn reference_6e9089ba6338ab05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e9089ba6338ab05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85f7ae1513036a04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85F7AE1513036A04,
        GROUP_NAME,
        "count_rust_pattern_85f7ae1513036a04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85f7ae1513036a04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85f7ae1513036a04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85f7ae1513036a04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85f7ae1513036a04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85f7ae1513036a04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85f7ae1513036a04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85f7ae1513036a04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85f7ae1513036a04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85f7ae1513036a04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85f7ae1513036a04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85f7ae1513036a04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85f7ae1513036a04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85f7ae1513036a04)]
    fn rust_85f7ae1513036a04(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85f7ae1513036a04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85f7ae1513036a04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85F7AE1513036A04,
        GROUP_NAME,
        "count_rust_pattern_85f7ae1513036a04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85f7ae1513036a04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85f7ae1513036a04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85f7ae1513036a04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85f7ae1513036a04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85f7ae1513036a04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85f7ae1513036a04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85f7ae1513036a04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85f7ae1513036a04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85f7ae1513036a04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85f7ae1513036a04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85f7ae1513036a04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85f7ae1513036a04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85f7ae1513036a04)]
    fn reference_85f7ae1513036a04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85f7ae1513036a04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2dee25e82370d65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D2DEE25E82370D65, GROUP_NAME, "count_rust_error_d2dee25e82370d65")]
    #[bench::empty(args = (0usize), setup = setup_rust_d2dee25e82370d65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2dee25e82370d65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2dee25e82370d65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2dee25e82370d65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2dee25e82370d65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2dee25e82370d65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2dee25e82370d65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2dee25e82370d65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2dee25e82370d65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2dee25e82370d65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2dee25e82370d65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2dee25e82370d65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2dee25e82370d65)]
    fn rust_d2dee25e82370d65(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2dee25e82370d65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2dee25e82370d65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2DEE25E82370D65,
        GROUP_NAME,
        "count_rust_error_d2dee25e82370d65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2dee25e82370d65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2dee25e82370d65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2dee25e82370d65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2dee25e82370d65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2dee25e82370d65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2dee25e82370d65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2dee25e82370d65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2dee25e82370d65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2dee25e82370d65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2dee25e82370d65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2dee25e82370d65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2dee25e82370d65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2dee25e82370d65)]
    fn reference_d2dee25e82370d65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2dee25e82370d65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d82b133a39cd55d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D82B133A39CD55D3,
        GROUP_NAME,
        "count_rust_warning_d82b133a39cd55d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d82b133a39cd55d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d82b133a39cd55d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d82b133a39cd55d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d82b133a39cd55d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d82b133a39cd55d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d82b133a39cd55d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d82b133a39cd55d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d82b133a39cd55d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d82b133a39cd55d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d82b133a39cd55d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d82b133a39cd55d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d82b133a39cd55d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d82b133a39cd55d3)]
    fn rust_d82b133a39cd55d3(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d82b133a39cd55d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d82b133a39cd55d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D82B133A39CD55D3,
        GROUP_NAME,
        "count_rust_warning_d82b133a39cd55d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d82b133a39cd55d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d82b133a39cd55d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d82b133a39cd55d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d82b133a39cd55d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d82b133a39cd55d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d82b133a39cd55d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d82b133a39cd55d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d82b133a39cd55d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d82b133a39cd55d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d82b133a39cd55d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d82b133a39cd55d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d82b133a39cd55d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d82b133a39cd55d3)]
    fn reference_d82b133a39cd55d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d82b133a39cd55d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_485ed46fb1d46a94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_485ED46FB1D46A94,
        GROUP_NAME,
        "count_java_equals_485ed46fb1d46a94"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_485ed46fb1d46a94)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_485ed46fb1d46a94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_485ed46fb1d46a94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_485ed46fb1d46a94)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_485ed46fb1d46a94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_485ed46fb1d46a94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_485ed46fb1d46a94)]
    #[bench::zero_run(args = (7usize), setup = setup_native_485ed46fb1d46a94)]
    #[bench::space_run(args = (8usize), setup = setup_native_485ed46fb1d46a94)]
    #[bench::newline_run(args = (9usize), setup = setup_native_485ed46fb1d46a94)]
    #[bench::alternating(args = (10usize), setup = setup_native_485ed46fb1d46a94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_485ed46fb1d46a94)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_485ed46fb1d46a94)]
    fn native_485ed46fb1d46a94(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_485ed46fb1d46a94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_485ed46fb1d46a94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_485ED46FB1D46A94,
        GROUP_NAME,
        "count_rust_equals_485ed46fb1d46a94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_485ed46fb1d46a94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_485ed46fb1d46a94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_485ed46fb1d46a94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_485ed46fb1d46a94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_485ed46fb1d46a94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_485ed46fb1d46a94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_485ed46fb1d46a94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_485ed46fb1d46a94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_485ed46fb1d46a94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_485ed46fb1d46a94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_485ed46fb1d46a94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_485ed46fb1d46a94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_485ed46fb1d46a94)]
    fn rust_485ed46fb1d46a94(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_485ed46fb1d46a94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_485ed46fb1d46a94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_485ED46FB1D46A94,
        GROUP_NAME,
        "count_rust_equals_485ed46fb1d46a94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_485ed46fb1d46a94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_485ed46fb1d46a94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_485ed46fb1d46a94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_485ed46fb1d46a94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_485ed46fb1d46a94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_485ed46fb1d46a94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_485ed46fb1d46a94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_485ed46fb1d46a94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_485ed46fb1d46a94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_485ed46fb1d46a94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_485ed46fb1d46a94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_485ed46fb1d46a94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_485ed46fb1d46a94)]
    fn reference_485ed46fb1d46a94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_485ed46fb1d46a94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fde7cb66a88316bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FDE7CB66A88316BD,
        GROUP_NAME,
        "count_java_serialversionuid_fde7cb66a88316bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fde7cb66a88316bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fde7cb66a88316bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fde7cb66a88316bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fde7cb66a88316bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fde7cb66a88316bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fde7cb66a88316bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fde7cb66a88316bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fde7cb66a88316bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_fde7cb66a88316bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fde7cb66a88316bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_fde7cb66a88316bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fde7cb66a88316bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fde7cb66a88316bd)]
    fn native_fde7cb66a88316bd(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fde7cb66a88316bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fde7cb66a88316bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FDE7CB66A88316BD,
        GROUP_NAME,
        "count_rust_serialversionuid_fde7cb66a88316bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fde7cb66a88316bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fde7cb66a88316bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fde7cb66a88316bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fde7cb66a88316bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fde7cb66a88316bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fde7cb66a88316bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fde7cb66a88316bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fde7cb66a88316bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fde7cb66a88316bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fde7cb66a88316bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fde7cb66a88316bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fde7cb66a88316bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fde7cb66a88316bd)]
    fn rust_fde7cb66a88316bd(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fde7cb66a88316bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fde7cb66a88316bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDE7CB66A88316BD,
        GROUP_NAME,
        "count_rust_serialversionuid_fde7cb66a88316bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fde7cb66a88316bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fde7cb66a88316bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fde7cb66a88316bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fde7cb66a88316bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fde7cb66a88316bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fde7cb66a88316bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fde7cb66a88316bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fde7cb66a88316bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fde7cb66a88316bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fde7cb66a88316bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fde7cb66a88316bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fde7cb66a88316bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fde7cb66a88316bd)]
    fn reference_fde7cb66a88316bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fde7cb66a88316bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_13f157b94a87c35b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_13F157B94A87C35B,
        GROUP_NAME,
        "count_java_bjava_lang_13f157b94a87c35b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_13f157b94a87c35b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_13f157b94a87c35b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_13f157b94a87c35b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_13f157b94a87c35b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_13f157b94a87c35b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_13f157b94a87c35b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_13f157b94a87c35b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_13f157b94a87c35b)]
    #[bench::space_run(args = (8usize), setup = setup_native_13f157b94a87c35b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_13f157b94a87c35b)]
    #[bench::alternating(args = (10usize), setup = setup_native_13f157b94a87c35b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_13f157b94a87c35b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_13f157b94a87c35b)]
    fn native_13f157b94a87c35b(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_13f157b94a87c35b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_13f157b94a87c35b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_13F157B94A87C35B,
        GROUP_NAME,
        "count_rust_bjava_lang_13f157b94a87c35b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_13f157b94a87c35b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_13f157b94a87c35b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_13f157b94a87c35b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_13f157b94a87c35b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_13f157b94a87c35b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_13f157b94a87c35b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_13f157b94a87c35b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_13f157b94a87c35b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_13f157b94a87c35b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_13f157b94a87c35b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_13f157b94a87c35b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_13f157b94a87c35b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_13f157b94a87c35b)]
    fn rust_13f157b94a87c35b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_13f157b94a87c35b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13f157b94a87c35b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13F157B94A87C35B,
        GROUP_NAME,
        "count_rust_bjava_lang_13f157b94a87c35b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13f157b94a87c35b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13f157b94a87c35b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13f157b94a87c35b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13f157b94a87c35b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13f157b94a87c35b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13f157b94a87c35b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13f157b94a87c35b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13f157b94a87c35b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13f157b94a87c35b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13f157b94a87c35b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13f157b94a87c35b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13f157b94a87c35b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13f157b94a87c35b)]
    fn reference_13f157b94a87c35b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13f157b94a87c35b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e423427022978ba9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E423427022978BA9,
        GROUP_NAME,
        "count_java_bmodule_b_e423427022978ba9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e423427022978ba9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e423427022978ba9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e423427022978ba9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e423427022978ba9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e423427022978ba9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e423427022978ba9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e423427022978ba9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e423427022978ba9)]
    #[bench::space_run(args = (8usize), setup = setup_native_e423427022978ba9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e423427022978ba9)]
    #[bench::alternating(args = (10usize), setup = setup_native_e423427022978ba9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e423427022978ba9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e423427022978ba9)]
    fn native_e423427022978ba9(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e423427022978ba9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e423427022978ba9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E423427022978BA9,
        GROUP_NAME,
        "count_rust_bmodule_b_e423427022978ba9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e423427022978ba9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e423427022978ba9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e423427022978ba9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e423427022978ba9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e423427022978ba9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e423427022978ba9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e423427022978ba9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e423427022978ba9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e423427022978ba9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e423427022978ba9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e423427022978ba9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e423427022978ba9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e423427022978ba9)]
    fn rust_e423427022978ba9(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e423427022978ba9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e423427022978ba9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E423427022978BA9,
        GROUP_NAME,
        "count_rust_bmodule_b_e423427022978ba9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e423427022978ba9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e423427022978ba9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e423427022978ba9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e423427022978ba9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e423427022978ba9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e423427022978ba9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e423427022978ba9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e423427022978ba9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e423427022978ba9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e423427022978ba9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e423427022978ba9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e423427022978ba9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e423427022978ba9)]
    fn reference_e423427022978ba9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e423427022978ba9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03b79862ce30148f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03B79862CE30148F,
        GROUP_NAME,
        "count_java_class_03b79862ce30148f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03b79862ce30148f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03b79862ce30148f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03b79862ce30148f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03b79862ce30148f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03b79862ce30148f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03b79862ce30148f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03b79862ce30148f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03b79862ce30148f)]
    #[bench::space_run(args = (8usize), setup = setup_native_03b79862ce30148f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03b79862ce30148f)]
    #[bench::alternating(args = (10usize), setup = setup_native_03b79862ce30148f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03b79862ce30148f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03b79862ce30148f)]
    fn native_03b79862ce30148f(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03b79862ce30148f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03b79862ce30148f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_03B79862CE30148F, GROUP_NAME, "count_rust_class_03b79862ce30148f")]
    #[bench::empty(args = (0usize), setup = setup_rust_03b79862ce30148f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03b79862ce30148f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03b79862ce30148f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03b79862ce30148f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03b79862ce30148f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03b79862ce30148f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03b79862ce30148f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03b79862ce30148f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03b79862ce30148f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03b79862ce30148f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03b79862ce30148f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03b79862ce30148f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03b79862ce30148f)]
    fn rust_03b79862ce30148f(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03b79862ce30148f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03b79862ce30148f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03B79862CE30148F,
        GROUP_NAME,
        "count_rust_class_03b79862ce30148f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03b79862ce30148f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03b79862ce30148f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03b79862ce30148f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03b79862ce30148f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03b79862ce30148f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03b79862ce30148f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03b79862ce30148f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03b79862ce30148f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03b79862ce30148f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03b79862ce30148f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03b79862ce30148f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03b79862ce30148f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03b79862ce30148f)]
    fn reference_03b79862ce30148f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03b79862ce30148f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_063b2003649d4841(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_063B2003649D4841,
        GROUP_NAME,
        "count_java_java_063b2003649d4841"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_063b2003649d4841)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_063b2003649d4841)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_063b2003649d4841)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_063b2003649d4841)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_063b2003649d4841)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_063b2003649d4841)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_063b2003649d4841)]
    #[bench::zero_run(args = (7usize), setup = setup_native_063b2003649d4841)]
    #[bench::space_run(args = (8usize), setup = setup_native_063b2003649d4841)]
    #[bench::newline_run(args = (9usize), setup = setup_native_063b2003649d4841)]
    #[bench::alternating(args = (10usize), setup = setup_native_063b2003649d4841)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_063b2003649d4841)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_063b2003649d4841)]
    fn native_063b2003649d4841(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_063b2003649d4841"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_063b2003649d4841(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_063B2003649D4841, GROUP_NAME, "count_rust_java_063b2003649d4841")]
    #[bench::empty(args = (0usize), setup = setup_rust_063b2003649d4841)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_063b2003649d4841)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_063b2003649d4841)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_063b2003649d4841)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_063b2003649d4841)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_063b2003649d4841)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_063b2003649d4841)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_063b2003649d4841)]
    #[bench::space_run(args = (8usize), setup = setup_rust_063b2003649d4841)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_063b2003649d4841)]
    #[bench::alternating(args = (10usize), setup = setup_rust_063b2003649d4841)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_063b2003649d4841)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_063b2003649d4841)]
    fn rust_063b2003649d4841(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_063b2003649d4841"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_063b2003649d4841(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_063B2003649D4841,
        GROUP_NAME,
        "count_rust_java_063b2003649d4841"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_063b2003649d4841)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_063b2003649d4841)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_063b2003649d4841)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_063b2003649d4841)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_063b2003649d4841)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_063b2003649d4841)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_063b2003649d4841)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_063b2003649d4841)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_063b2003649d4841)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_063b2003649d4841)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_063b2003649d4841)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_063b2003649d4841)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_063b2003649d4841)]
    fn reference_063b2003649d4841(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_063b2003649d4841"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b0b7c2b222356a07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B0B7C2B222356A07,
        GROUP_NAME,
        "count_java_spotbugs_jar_b0b7c2b222356a07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b0b7c2b222356a07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b0b7c2b222356a07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b0b7c2b222356a07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b0b7c2b222356a07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b0b7c2b222356a07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b0b7c2b222356a07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b0b7c2b222356a07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b0b7c2b222356a07)]
    #[bench::space_run(args = (8usize), setup = setup_native_b0b7c2b222356a07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b0b7c2b222356a07)]
    #[bench::alternating(args = (10usize), setup = setup_native_b0b7c2b222356a07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b0b7c2b222356a07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b0b7c2b222356a07)]
    fn native_b0b7c2b222356a07(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b0b7c2b222356a07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0b7c2b222356a07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0B7C2B222356A07,
        GROUP_NAME,
        "count_rust_spotbugs_jar_b0b7c2b222356a07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0b7c2b222356a07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0b7c2b222356a07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0b7c2b222356a07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0b7c2b222356a07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0b7c2b222356a07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0b7c2b222356a07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0b7c2b222356a07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0b7c2b222356a07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0b7c2b222356a07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0b7c2b222356a07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0b7c2b222356a07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0b7c2b222356a07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0b7c2b222356a07)]
    fn rust_b0b7c2b222356a07(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0b7c2b222356a07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0b7c2b222356a07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0B7C2B222356A07,
        GROUP_NAME,
        "count_rust_spotbugs_jar_b0b7c2b222356a07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0b7c2b222356a07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0b7c2b222356a07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0b7c2b222356a07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0b7c2b222356a07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0b7c2b222356a07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0b7c2b222356a07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0b7c2b222356a07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0b7c2b222356a07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0b7c2b222356a07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0b7c2b222356a07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0b7c2b222356a07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0b7c2b222356a07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0b7c2b222356a07)]
    fn reference_b0b7c2b222356a07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0b7c2b222356a07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b13b2864a9991bd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B13B2864A9991BD8, GROUP_NAME, "count_java_xml_b13b2864a9991bd8")]
    #[bench::empty(args = (0usize), setup = setup_native_b13b2864a9991bd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b13b2864a9991bd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b13b2864a9991bd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b13b2864a9991bd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b13b2864a9991bd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b13b2864a9991bd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b13b2864a9991bd8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b13b2864a9991bd8)]
    #[bench::space_run(args = (8usize), setup = setup_native_b13b2864a9991bd8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b13b2864a9991bd8)]
    #[bench::alternating(args = (10usize), setup = setup_native_b13b2864a9991bd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b13b2864a9991bd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b13b2864a9991bd8)]
    fn native_b13b2864a9991bd8(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b13b2864a9991bd8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b13b2864a9991bd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B13B2864A9991BD8, GROUP_NAME, "count_rust_xml_b13b2864a9991bd8")]
    #[bench::empty(args = (0usize), setup = setup_rust_b13b2864a9991bd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b13b2864a9991bd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b13b2864a9991bd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b13b2864a9991bd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b13b2864a9991bd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b13b2864a9991bd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b13b2864a9991bd8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b13b2864a9991bd8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b13b2864a9991bd8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b13b2864a9991bd8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b13b2864a9991bd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b13b2864a9991bd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b13b2864a9991bd8)]
    fn rust_b13b2864a9991bd8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b13b2864a9991bd8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b13b2864a9991bd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B13B2864A9991BD8,
        GROUP_NAME,
        "count_rust_xml_b13b2864a9991bd8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b13b2864a9991bd8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b13b2864a9991bd8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b13b2864a9991bd8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b13b2864a9991bd8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b13b2864a9991bd8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b13b2864a9991bd8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b13b2864a9991bd8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b13b2864a9991bd8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b13b2864a9991bd8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b13b2864a9991bd8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b13b2864a9991bd8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b13b2864a9991bd8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b13b2864a9991bd8)]
    fn reference_b13b2864a9991bd8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b13b2864a9991bd8"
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
                criterion::BenchmarkId::new(RUST_6E9089BA6338AB05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e9089ba6338ab05(regime);
                    bencher.iter(|| rust_6e9089ba6338ab05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E9089BA6338AB05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e9089ba6338ab05(regime);
                    bencher.iter(|| reference_6e9089ba6338ab05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85F7AE1513036A04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85f7ae1513036a04(regime);
                    bencher.iter(|| rust_85f7ae1513036a04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85F7AE1513036A04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85f7ae1513036a04(regime);
                    bencher.iter(|| reference_85f7ae1513036a04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2DEE25E82370D65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2dee25e82370d65(regime);
                    bencher.iter(|| rust_d2dee25e82370d65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2DEE25E82370D65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2dee25e82370d65(regime);
                    bencher.iter(|| reference_d2dee25e82370d65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D82B133A39CD55D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d82b133a39cd55d3(regime);
                    bencher.iter(|| rust_d82b133a39cd55d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D82B133A39CD55D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d82b133a39cd55d3(regime);
                    bencher.iter(|| reference_d82b133a39cd55d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_485ED46FB1D46A94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_485ed46fb1d46a94(regime);
                    bencher.iter(|| native_485ed46fb1d46a94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_485ED46FB1D46A94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_485ed46fb1d46a94(regime);
                    bencher.iter(|| rust_485ed46fb1d46a94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_485ED46FB1D46A94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_485ed46fb1d46a94(regime);
                    bencher.iter(|| reference_485ed46fb1d46a94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FDE7CB66A88316BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fde7cb66a88316bd(regime);
                    bencher.iter(|| native_fde7cb66a88316bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDE7CB66A88316BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fde7cb66a88316bd(regime);
                    bencher.iter(|| rust_fde7cb66a88316bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDE7CB66A88316BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fde7cb66a88316bd(regime);
                    bencher.iter(|| reference_fde7cb66a88316bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_13F157B94A87C35B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_13f157b94a87c35b(regime);
                    bencher.iter(|| native_13f157b94a87c35b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_13F157B94A87C35B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_13f157b94a87c35b(regime);
                    bencher.iter(|| rust_13f157b94a87c35b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13F157B94A87C35B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13f157b94a87c35b(regime);
                    bencher.iter(|| reference_13f157b94a87c35b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E423427022978BA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e423427022978ba9(regime);
                    bencher.iter(|| native_e423427022978ba9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E423427022978BA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e423427022978ba9(regime);
                    bencher.iter(|| rust_e423427022978ba9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E423427022978BA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e423427022978ba9(regime);
                    bencher.iter(|| reference_e423427022978ba9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03B79862CE30148F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03b79862ce30148f(regime);
                    bencher.iter(|| native_03b79862ce30148f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03B79862CE30148F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03b79862ce30148f(regime);
                    bencher.iter(|| rust_03b79862ce30148f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03B79862CE30148F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03b79862ce30148f(regime);
                    bencher.iter(|| reference_03b79862ce30148f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_063B2003649D4841.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_063b2003649d4841(regime);
                    bencher.iter(|| native_063b2003649d4841(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_063B2003649D4841.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_063b2003649d4841(regime);
                    bencher.iter(|| rust_063b2003649d4841(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_063B2003649D4841.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_063b2003649d4841(regime);
                    bencher.iter(|| reference_063b2003649d4841(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B0B7C2B222356A07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b0b7c2b222356a07(regime);
                    bencher.iter(|| native_b0b7c2b222356a07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0B7C2B222356A07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0b7c2b222356a07(regime);
                    bencher.iter(|| rust_b0b7c2b222356a07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0B7C2B222356A07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0b7c2b222356a07(regime);
                    bencher.iter(|| reference_b0b7c2b222356a07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B13B2864A9991BD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b13b2864a9991bd8(regime);
                    bencher.iter(|| native_b13b2864a9991bd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B13B2864A9991BD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b13b2864a9991bd8(regime);
                    bencher.iter(|| rust_b13b2864a9991bd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B13B2864A9991BD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b13b2864a9991bd8(regime);
                    bencher.iter(|| reference_b13b2864a9991bd8(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_6E9089BA6338AB05 , REFERENCE_6E9089BA6338AB05 , RUST_85F7AE1513036A04 , REFERENCE_85F7AE1513036A04 , RUST_D2DEE25E82370D65 , REFERENCE_D2DEE25E82370D65 , RUST_D82B133A39CD55D3 , REFERENCE_D82B133A39CD55D3 , NATIVE_485ED46FB1D46A94 , RUST_485ED46FB1D46A94 , REFERENCE_485ED46FB1D46A94 , NATIVE_FDE7CB66A88316BD , RUST_FDE7CB66A88316BD , REFERENCE_FDE7CB66A88316BD , NATIVE_13F157B94A87C35B , RUST_13F157B94A87C35B , REFERENCE_13F157B94A87C35B , NATIVE_E423427022978BA9 , RUST_E423427022978BA9 , REFERENCE_E423427022978BA9 , NATIVE_03B79862CE30148F , RUST_03B79862CE30148F , REFERENCE_03B79862CE30148F , NATIVE_063B2003649D4841 , RUST_063B2003649D4841 , REFERENCE_063B2003649D4841 , NATIVE_B0B7C2B222356A07 , RUST_B0B7C2B222356A07 , REFERENCE_B0B7C2B222356A07 , NATIVE_B13B2864A9991BD8 , RUST_B13B2864A9991BD8 , REFERENCE_B13B2864A9991BD8] , } , } ,);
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
