#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    reason = "benchmark harness"
)]

use std::sync::OnceLock;

use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, BenchmarkId, Criterion};
use regexity::{Regex, regex};

include!("support/gungraun_config.rs");
include!("support/instruction_label.rs");

regex!(RareSuffixBefore, r"[a-z]*needle\z", force_backend = Cps);
regex!(RareSuffixAfter, r"[a-z]*needle\z");
regex!(DenseSuffixBefore, r"[a-z]*a\z", force_backend = Cps);
regex!(DenseSuffixAfter, r"[a-z]*a\z");
regex!(RareClassBefore, r"[a-z]*[Q]\z", force_backend = Cps);
regex!(RareClassAfter, r"[a-z]*[Q]\z");
regex!(RangeClassBefore, r"[a-z]*[Q-Z]\z", force_backend = Cps);
regex!(RangeClassAfter, r"[a-z]*[Q-Z]\z");
regex!(FoldedClassBefore, r"[a-z]*(?i:[q])\z", force_backend = Cps);
regex!(FoldedClassAfter, r"[a-z]*(?i:[q])\z");
regex!(
    NegatedClassBefore,
    r"[a-z]*[^a-z]\z",
    bytes,
    force_backend = Cps
);
regex!(NegatedClassAfter, r"[a-z]*[^a-z]\z", bytes);
regex!(DenseClassBefore, r"[a-z]*[a-z]\z", force_backend = Cps);
regex!(DenseClassAfter, r"[a-z]*[a-z]\z");
regex!(
    EndZClassBefore,
    r"[a-z]*[Q]\Z",
    dialect = Pcre,
    force_backend = Cps
);
regex!(EndZClassAfter, r"[a-z]*[Q]\Z", dialect = Pcre);
regex!(
    EndZAnyClassBefore,
    r"[a-z]*[Q]\Z",
    dialect = Java,
    force_backend = Cps
);
regex!(EndZAnyClassAfter, r"[a-z]*[Q]\Z", dialect = Java);
regex!(
    AssertionMissBefore,
    r"((?s:.){1,64}(?m:^)[a-z]*)\z",
    dialect = Java,
    force_backend = Cps
);
regex!(
    AssertionMissAfter,
    r"((?s:.){1,64}(?m:^)[a-z]*)\z",
    dialect = Java
);
regex!(
    AssertionHitBefore,
    r"(?s:.)*(?m:^needle)\z",
    dialect = Java,
    force_backend = Cps
);
regex!(AssertionHitAfter, r"(?s:.)*(?m:^needle)\z", dialect = Java);
regex!(
    AssertionDenseBefore,
    r"(?s:.)*(?m:^a)\z",
    dialect = Java,
    force_backend = Cps
);
regex!(AssertionDenseAfter, r"(?s:.)*(?m:^a)\z", dialect = Java);

#[derive(Clone, Copy)]
enum InputKind {
    RareMiss,
    RareHit,
    Dense,
    ClassMiss,
    ClassHit,
    EndZMiss,
    EndZHit,
    EndZAnyMiss,
    EndZAnyHit,
    AssertionMiss,
    AssertionHit,
    AssertionDense,
}

struct Case {
    name: &'static str,
    len: usize,
    kind: InputKind,
    run: fn(&str) -> usize,
    expected: usize,
}

macro_rules! case {
    ($name:expr, $len:literal, $kind:ident, $run:expr, $expected:literal) => {
        Case {
            name: $name,
            len: $len,
            kind: InputKind::$kind,
            run: $run,
            expected: $expected,
        }
    };
}

macro_rules! class_case {
    ($name:literal, $len:literal, $kind:ident, $run:expr, $expected:literal) => {
        case!(
            concat!($name, "-", stringify!($len)),
            $len,
            $kind,
            $run,
            $expected
        )
    };
}

const CASES: &[Case] = &[
    case!(
        "rare-suffix-miss-before-256",
        256,
        RareMiss,
        |s| RareSuffixBefore.count(s),
        0
    ),
    case!(
        "rare-suffix-miss-after-256",
        256,
        RareMiss,
        |s| RareSuffixAfter.count(s),
        0
    ),
    case!(
        "rare-suffix-hit-before-256",
        256,
        RareHit,
        |s| RareSuffixBefore.count(s),
        1
    ),
    case!(
        "rare-suffix-hit-after-256",
        256,
        RareHit,
        |s| RareSuffixAfter.count(s),
        1
    ),
    case!(
        "dense-suffix-before-256",
        256,
        Dense,
        |s| DenseSuffixBefore.count(s),
        1
    ),
    case!(
        "dense-suffix-after-256",
        256,
        Dense,
        |s| DenseSuffixAfter.count(s),
        1
    ),
    case!(
        "rare-suffix-miss-before-4096",
        4_096,
        RareMiss,
        |s| RareSuffixBefore.count(s),
        0
    ),
    case!(
        "rare-suffix-miss-after-4096",
        4_096,
        RareMiss,
        |s| RareSuffixAfter.count(s),
        0
    ),
    case!(
        "rare-suffix-hit-before-4096",
        4_096,
        RareHit,
        |s| RareSuffixBefore.count(s),
        1
    ),
    case!(
        "rare-suffix-hit-after-4096",
        4_096,
        RareHit,
        |s| RareSuffixAfter.count(s),
        1
    ),
    case!(
        "dense-suffix-before-4096",
        4_096,
        Dense,
        |s| DenseSuffixBefore.count(s),
        1
    ),
    case!(
        "dense-suffix-after-4096",
        4_096,
        Dense,
        |s| DenseSuffixAfter.count(s),
        1
    ),
    case!(
        "rare-suffix-miss-before-65536",
        65_536,
        RareMiss,
        |s| RareSuffixBefore.count(s),
        0
    ),
    case!(
        "rare-suffix-miss-after-65536",
        65_536,
        RareMiss,
        |s| RareSuffixAfter.count(s),
        0
    ),
    case!(
        "rare-suffix-hit-before-65536",
        65_536,
        RareHit,
        |s| RareSuffixBefore.count(s),
        1
    ),
    case!(
        "rare-suffix-hit-after-65536",
        65_536,
        RareHit,
        |s| RareSuffixAfter.count(s),
        1
    ),
    case!(
        "dense-suffix-before-65536",
        65_536,
        Dense,
        |s| DenseSuffixBefore.count(s),
        1
    ),
    case!(
        "dense-suffix-after-65536",
        65_536,
        Dense,
        |s| DenseSuffixAfter.count(s),
        1
    ),
    class_case!(
        "rare-class-miss-before",
        256,
        ClassMiss,
        |s| RareClassBefore.count(s),
        0
    ),
    class_case!(
        "rare-class-miss-after",
        256,
        ClassMiss,
        |s| RareClassAfter.count(s),
        0
    ),
    class_case!(
        "rare-class-hit-before",
        256,
        ClassHit,
        |s| RareClassBefore.count(s),
        1
    ),
    class_case!(
        "rare-class-hit-after",
        256,
        ClassHit,
        |s| RareClassAfter.count(s),
        1
    ),
    class_case!(
        "range-class-miss-before",
        256,
        ClassMiss,
        |s| RangeClassBefore.count(s),
        0
    ),
    class_case!(
        "range-class-miss-after",
        256,
        ClassMiss,
        |s| RangeClassAfter.count(s),
        0
    ),
    class_case!(
        "folded-class-miss-before",
        256,
        ClassMiss,
        |s| FoldedClassBefore.count(s),
        0
    ),
    class_case!(
        "folded-class-miss-after",
        256,
        ClassMiss,
        |s| FoldedClassAfter.count(s),
        0
    ),
    class_case!(
        "negated-class-miss-before",
        256,
        ClassMiss,
        |s| NegatedClassBefore.count(s),
        0
    ),
    class_case!(
        "negated-class-miss-after",
        256,
        ClassMiss,
        |s| NegatedClassAfter.count(s),
        0
    ),
    class_case!(
        "dense-class-before",
        256,
        Dense,
        |s| DenseClassBefore.count(s),
        1
    ),
    class_case!(
        "dense-class-after",
        256,
        Dense,
        |s| DenseClassAfter.count(s),
        1
    ),
    class_case!(
        "endz-class-miss-before",
        256,
        EndZMiss,
        |s| EndZClassBefore.count(s),
        0
    ),
    class_case!(
        "endz-class-miss-after",
        256,
        EndZMiss,
        |s| EndZClassAfter.count(s),
        0
    ),
    class_case!(
        "endz-class-hit-before",
        256,
        EndZHit,
        |s| EndZClassBefore.count(s),
        1
    ),
    class_case!(
        "endz-class-hit-after",
        256,
        EndZHit,
        |s| EndZClassAfter.count(s),
        1
    ),
    class_case!(
        "endzany-class-miss-before",
        256,
        EndZAnyMiss,
        |s| EndZAnyClassBefore.count(s),
        0
    ),
    class_case!(
        "endzany-class-miss-after",
        256,
        EndZAnyMiss,
        |s| EndZAnyClassAfter.count(s),
        0
    ),
    class_case!(
        "endzany-class-hit-before",
        256,
        EndZAnyHit,
        |s| EndZAnyClassBefore.count(s),
        1
    ),
    class_case!(
        "endzany-class-hit-after",
        256,
        EndZAnyHit,
        |s| EndZAnyClassAfter.count(s),
        1
    ),
    class_case!(
        "rare-class-miss-before",
        4096,
        ClassMiss,
        |s| RareClassBefore.count(s),
        0
    ),
    class_case!(
        "rare-class-miss-after",
        4096,
        ClassMiss,
        |s| RareClassAfter.count(s),
        0
    ),
    class_case!(
        "rare-class-hit-before",
        4096,
        ClassHit,
        |s| RareClassBefore.count(s),
        1
    ),
    class_case!(
        "rare-class-hit-after",
        4096,
        ClassHit,
        |s| RareClassAfter.count(s),
        1
    ),
    class_case!(
        "range-class-miss-before",
        4096,
        ClassMiss,
        |s| RangeClassBefore.count(s),
        0
    ),
    class_case!(
        "range-class-miss-after",
        4096,
        ClassMiss,
        |s| RangeClassAfter.count(s),
        0
    ),
    class_case!(
        "folded-class-miss-before",
        4096,
        ClassMiss,
        |s| FoldedClassBefore.count(s),
        0
    ),
    class_case!(
        "folded-class-miss-after",
        4096,
        ClassMiss,
        |s| FoldedClassAfter.count(s),
        0
    ),
    class_case!(
        "negated-class-miss-before",
        4096,
        ClassMiss,
        |s| NegatedClassBefore.count(s),
        0
    ),
    class_case!(
        "negated-class-miss-after",
        4096,
        ClassMiss,
        |s| NegatedClassAfter.count(s),
        0
    ),
    class_case!(
        "dense-class-before",
        4096,
        Dense,
        |s| DenseClassBefore.count(s),
        1
    ),
    class_case!(
        "dense-class-after",
        4096,
        Dense,
        |s| DenseClassAfter.count(s),
        1
    ),
    class_case!(
        "endz-class-miss-before",
        4096,
        EndZMiss,
        |s| EndZClassBefore.count(s),
        0
    ),
    class_case!(
        "endz-class-miss-after",
        4096,
        EndZMiss,
        |s| EndZClassAfter.count(s),
        0
    ),
    class_case!(
        "endz-class-hit-before",
        4096,
        EndZHit,
        |s| EndZClassBefore.count(s),
        1
    ),
    class_case!(
        "endz-class-hit-after",
        4096,
        EndZHit,
        |s| EndZClassAfter.count(s),
        1
    ),
    class_case!(
        "endzany-class-miss-before",
        4096,
        EndZAnyMiss,
        |s| EndZAnyClassBefore.count(s),
        0
    ),
    class_case!(
        "endzany-class-miss-after",
        4096,
        EndZAnyMiss,
        |s| EndZAnyClassAfter.count(s),
        0
    ),
    class_case!(
        "endzany-class-hit-before",
        4096,
        EndZAnyHit,
        |s| EndZAnyClassBefore.count(s),
        1
    ),
    class_case!(
        "endzany-class-hit-after",
        4096,
        EndZAnyHit,
        |s| EndZAnyClassAfter.count(s),
        1
    ),
    class_case!(
        "rare-class-miss-before",
        65536,
        ClassMiss,
        |s| RareClassBefore.count(s),
        0
    ),
    class_case!(
        "rare-class-miss-after",
        65536,
        ClassMiss,
        |s| RareClassAfter.count(s),
        0
    ),
    class_case!(
        "rare-class-hit-before",
        65536,
        ClassHit,
        |s| RareClassBefore.count(s),
        1
    ),
    class_case!(
        "rare-class-hit-after",
        65536,
        ClassHit,
        |s| RareClassAfter.count(s),
        1
    ),
    class_case!(
        "range-class-miss-before",
        65536,
        ClassMiss,
        |s| RangeClassBefore.count(s),
        0
    ),
    class_case!(
        "range-class-miss-after",
        65536,
        ClassMiss,
        |s| RangeClassAfter.count(s),
        0
    ),
    class_case!(
        "folded-class-miss-before",
        65536,
        ClassMiss,
        |s| FoldedClassBefore.count(s),
        0
    ),
    class_case!(
        "folded-class-miss-after",
        65536,
        ClassMiss,
        |s| FoldedClassAfter.count(s),
        0
    ),
    class_case!(
        "negated-class-miss-before",
        65536,
        ClassMiss,
        |s| NegatedClassBefore.count(s),
        0
    ),
    class_case!(
        "negated-class-miss-after",
        65536,
        ClassMiss,
        |s| NegatedClassAfter.count(s),
        0
    ),
    class_case!(
        "dense-class-before",
        65536,
        Dense,
        |s| DenseClassBefore.count(s),
        1
    ),
    class_case!(
        "dense-class-after",
        65536,
        Dense,
        |s| DenseClassAfter.count(s),
        1
    ),
    class_case!(
        "endz-class-miss-before",
        65536,
        EndZMiss,
        |s| EndZClassBefore.count(s),
        0
    ),
    class_case!(
        "endz-class-miss-after",
        65536,
        EndZMiss,
        |s| EndZClassAfter.count(s),
        0
    ),
    class_case!(
        "endz-class-hit-before",
        65536,
        EndZHit,
        |s| EndZClassBefore.count(s),
        1
    ),
    class_case!(
        "endz-class-hit-after",
        65536,
        EndZHit,
        |s| EndZClassAfter.count(s),
        1
    ),
    class_case!(
        "endzany-class-miss-before",
        65536,
        EndZAnyMiss,
        |s| EndZAnyClassBefore.count(s),
        0
    ),
    class_case!(
        "endzany-class-miss-after",
        65536,
        EndZAnyMiss,
        |s| EndZAnyClassAfter.count(s),
        0
    ),
    class_case!(
        "endzany-class-hit-before",
        65536,
        EndZAnyHit,
        |s| EndZAnyClassBefore.count(s),
        1
    ),
    class_case!(
        "endzany-class-hit-after",
        65536,
        EndZAnyHit,
        |s| EndZAnyClassAfter.count(s),
        1
    ),
    class_case!(
        "assertion-miss-before",
        256,
        AssertionMiss,
        |s| { AssertionMissBefore.count(s) },
        0
    ),
    class_case!(
        "assertion-miss-after",
        256,
        AssertionMiss,
        |s| { AssertionMissAfter.count(s) },
        0
    ),
    class_case!(
        "assertion-hit-before",
        256,
        AssertionHit,
        |s| { AssertionHitBefore.count(s) },
        1
    ),
    class_case!(
        "assertion-hit-after",
        256,
        AssertionHit,
        |s| { AssertionHitAfter.count(s) },
        1
    ),
    class_case!(
        "assertion-dense-before",
        256,
        AssertionDense,
        |s| { AssertionDenseBefore.count(s) },
        1
    ),
    class_case!(
        "assertion-dense-after",
        256,
        AssertionDense,
        |s| { AssertionDenseAfter.count(s) },
        1
    ),
    class_case!(
        "assertion-miss-before",
        4096,
        AssertionMiss,
        |s| { AssertionMissBefore.count(s) },
        0
    ),
    class_case!(
        "assertion-miss-after",
        4096,
        AssertionMiss,
        |s| { AssertionMissAfter.count(s) },
        0
    ),
    class_case!(
        "assertion-hit-before",
        4096,
        AssertionHit,
        |s| { AssertionHitBefore.count(s) },
        1
    ),
    class_case!(
        "assertion-hit-after",
        4096,
        AssertionHit,
        |s| { AssertionHitAfter.count(s) },
        1
    ),
    class_case!(
        "assertion-dense-before",
        4096,
        AssertionDense,
        |s| { AssertionDenseBefore.count(s) },
        1
    ),
    class_case!(
        "assertion-dense-after",
        4096,
        AssertionDense,
        |s| { AssertionDenseAfter.count(s) },
        1
    ),
    class_case!(
        "assertion-miss-before",
        65536,
        AssertionMiss,
        |s| { AssertionMissBefore.count(s) },
        0
    ),
    class_case!(
        "assertion-miss-after",
        65536,
        AssertionMiss,
        |s| { AssertionMissAfter.count(s) },
        0
    ),
    class_case!(
        "assertion-hit-before",
        65536,
        AssertionHit,
        |s| { AssertionHitBefore.count(s) },
        1
    ),
    class_case!(
        "assertion-hit-after",
        65536,
        AssertionHit,
        |s| { AssertionHitAfter.count(s) },
        1
    ),
    class_case!(
        "assertion-dense-before",
        65536,
        AssertionDense,
        |s| { AssertionDenseBefore.count(s) },
        1
    ),
    class_case!(
        "assertion-dense-after",
        65536,
        AssertionDense,
        |s| { AssertionDenseAfter.count(s) },
        1
    ),
];

struct Prepared {
    run: fn(&str) -> usize,
    input: String,
    expected: usize,
}

fn setup(index: usize) -> Prepared {
    let case = &CASES[index];
    record_instruction_label("reverse", CASE_IDS[index], case.name);
    let input = match case.kind {
        InputKind::RareMiss
        | InputKind::Dense
        | InputKind::ClassMiss
        | InputKind::AssertionMiss => "a".repeat(case.len),
        InputKind::RareHit => {
            let mut input = "a".repeat(case.len - "needle".len());
            input.push_str("needle");
            input
        }
        InputKind::ClassHit => {
            let mut input = "a".repeat(case.len - 1);
            input.push('Q');
            input
        }
        InputKind::EndZMiss => {
            let mut input = "a".repeat(case.len - 1);
            input.push('\n');
            input
        }
        InputKind::EndZHit => {
            let mut input = "a".repeat(case.len - 2);
            input.push_str("Q\n");
            input
        }
        InputKind::EndZAnyMiss => {
            let mut input = "a".repeat(case.len - '\u{2028}'.len_utf8());
            input.push('\u{2028}');
            input
        }
        InputKind::EndZAnyHit => {
            let mut input = "a".repeat(case.len - 1 - '\u{2028}'.len_utf8());
            input.push('Q');
            input.push('\u{2028}');
            input
        }
        InputKind::AssertionHit => {
            let mut input = "a".repeat(case.len - 3 - "needle".len());
            input.push('\u{2028}');
            input.push_str("needle");
            input
        }
        InputKind::AssertionDense => {
            let mut input = String::with_capacity(case.len);
            while input.len() + 2 <= case.len {
                input.push_str("\na");
            }
            if input.len() < case.len {
                input.insert(0, 'a');
            }
            input
        }
    };
    let actual = (case.run)(&input);
    assert_eq!(actual, case.expected, "{}", case.name);
    Prepared {
        run: case.run,
        input,
        expected: case.expected,
    }
}

#[metabench::benchmark(REVERSE, "reverse_plans", "count")]
#[bench::rare_suffix_miss_forced_cps_256(args = (0usize), setup = setup)]
#[bench::rare_suffix_miss_selected_256(args = (1usize), setup = setup)]
#[bench::rare_suffix_hit_forced_cps_256(args = (2usize), setup = setup)]
#[bench::rare_suffix_hit_selected_256(args = (3usize), setup = setup)]
#[bench::dense_suffix_forced_cps_256(args = (4usize), setup = setup)]
#[bench::dense_suffix_selected_256(args = (5usize), setup = setup)]
#[bench::rare_suffix_miss_forced_cps_4096(args = (6usize), setup = setup)]
#[bench::rare_suffix_miss_selected_4096(args = (7usize), setup = setup)]
#[bench::rare_suffix_hit_forced_cps_4096(args = (8usize), setup = setup)]
#[bench::rare_suffix_hit_selected_4096(args = (9usize), setup = setup)]
#[bench::dense_suffix_forced_cps_4096(args = (10usize), setup = setup)]
#[bench::dense_suffix_selected_4096(args = (11usize), setup = setup)]
#[bench::rare_suffix_miss_forced_cps_65536(args = (12usize), setup = setup)]
#[bench::rare_suffix_miss_selected_65536(args = (13usize), setup = setup)]
#[bench::rare_suffix_hit_forced_cps_65536(args = (14usize), setup = setup)]
#[bench::rare_suffix_hit_selected_65536(args = (15usize), setup = setup)]
#[bench::dense_suffix_forced_cps_65536(args = (16usize), setup = setup)]
#[bench::dense_suffix_selected_65536(args = (17usize), setup = setup)]
#[bench::rare_class_miss_forced_cps_256(args = (18usize), setup = setup)]
#[bench::rare_class_miss_selected_256(args = (19usize), setup = setup)]
#[bench::rare_class_hit_forced_cps_256(args = (20usize), setup = setup)]
#[bench::rare_class_hit_selected_256(args = (21usize), setup = setup)]
#[bench::range_class_miss_forced_cps_256(args = (22usize), setup = setup)]
#[bench::range_class_miss_selected_256(args = (23usize), setup = setup)]
#[bench::folded_class_miss_forced_cps_256(args = (24usize), setup = setup)]
#[bench::folded_class_miss_selected_256(args = (25usize), setup = setup)]
#[bench::negated_class_miss_forced_cps_256(args = (26usize), setup = setup)]
#[bench::negated_class_miss_selected_256(args = (27usize), setup = setup)]
#[bench::dense_class_forced_cps_256(args = (28usize), setup = setup)]
#[bench::dense_class_selected_256(args = (29usize), setup = setup)]
#[bench::endz_class_miss_forced_cps_256(args = (30usize), setup = setup)]
#[bench::endz_class_miss_selected_256(args = (31usize), setup = setup)]
#[bench::endz_class_hit_forced_cps_256(args = (32usize), setup = setup)]
#[bench::endz_class_hit_selected_256(args = (33usize), setup = setup)]
#[bench::endzany_class_miss_forced_cps_256(args = (34usize), setup = setup)]
#[bench::endzany_class_miss_selected_256(args = (35usize), setup = setup)]
#[bench::endzany_class_hit_forced_cps_256(args = (36usize), setup = setup)]
#[bench::endzany_class_hit_selected_256(args = (37usize), setup = setup)]
#[bench::rare_class_miss_forced_cps_4096(args = (38usize), setup = setup)]
#[bench::rare_class_miss_selected_4096(args = (39usize), setup = setup)]
#[bench::rare_class_hit_forced_cps_4096(args = (40usize), setup = setup)]
#[bench::rare_class_hit_selected_4096(args = (41usize), setup = setup)]
#[bench::range_class_miss_forced_cps_4096(args = (42usize), setup = setup)]
#[bench::range_class_miss_selected_4096(args = (43usize), setup = setup)]
#[bench::folded_class_miss_forced_cps_4096(args = (44usize), setup = setup)]
#[bench::folded_class_miss_selected_4096(args = (45usize), setup = setup)]
#[bench::negated_class_miss_forced_cps_4096(args = (46usize), setup = setup)]
#[bench::negated_class_miss_selected_4096(args = (47usize), setup = setup)]
#[bench::dense_class_forced_cps_4096(args = (48usize), setup = setup)]
#[bench::dense_class_selected_4096(args = (49usize), setup = setup)]
#[bench::endz_class_miss_forced_cps_4096(args = (50usize), setup = setup)]
#[bench::endz_class_miss_selected_4096(args = (51usize), setup = setup)]
#[bench::endz_class_hit_forced_cps_4096(args = (52usize), setup = setup)]
#[bench::endz_class_hit_selected_4096(args = (53usize), setup = setup)]
#[bench::endzany_class_miss_forced_cps_4096(args = (54usize), setup = setup)]
#[bench::endzany_class_miss_selected_4096(args = (55usize), setup = setup)]
#[bench::endzany_class_hit_forced_cps_4096(args = (56usize), setup = setup)]
#[bench::endzany_class_hit_selected_4096(args = (57usize), setup = setup)]
#[bench::rare_class_miss_forced_cps_65536(args = (58usize), setup = setup)]
#[bench::rare_class_miss_selected_65536(args = (59usize), setup = setup)]
#[bench::rare_class_hit_forced_cps_65536(args = (60usize), setup = setup)]
#[bench::rare_class_hit_selected_65536(args = (61usize), setup = setup)]
#[bench::range_class_miss_forced_cps_65536(args = (62usize), setup = setup)]
#[bench::range_class_miss_selected_65536(args = (63usize), setup = setup)]
#[bench::folded_class_miss_forced_cps_65536(args = (64usize), setup = setup)]
#[bench::folded_class_miss_selected_65536(args = (65usize), setup = setup)]
#[bench::negated_class_miss_forced_cps_65536(args = (66usize), setup = setup)]
#[bench::negated_class_miss_selected_65536(args = (67usize), setup = setup)]
#[bench::dense_class_forced_cps_65536(args = (68usize), setup = setup)]
#[bench::dense_class_selected_65536(args = (69usize), setup = setup)]
#[bench::endz_class_miss_forced_cps_65536(args = (70usize), setup = setup)]
#[bench::endz_class_miss_selected_65536(args = (71usize), setup = setup)]
#[bench::endz_class_hit_forced_cps_65536(args = (72usize), setup = setup)]
#[bench::endz_class_hit_selected_65536(args = (73usize), setup = setup)]
#[bench::endzany_class_miss_forced_cps_65536(args = (74usize), setup = setup)]
#[bench::endzany_class_miss_selected_65536(args = (75usize), setup = setup)]
#[bench::endzany_class_hit_forced_cps_65536(args = (76usize), setup = setup)]
#[bench::endzany_class_hit_selected_65536(args = (77usize), setup = setup)]
#[bench::assertion_miss_forced_cps_256(args = (78usize), setup = setup)]
#[bench::assertion_miss_selected_256(args = (79usize), setup = setup)]
#[bench::assertion_hit_forced_cps_256(args = (80usize), setup = setup)]
#[bench::assertion_hit_selected_256(args = (81usize), setup = setup)]
#[bench::assertion_dense_forced_cps_256(args = (82usize), setup = setup)]
#[bench::assertion_dense_selected_256(args = (83usize), setup = setup)]
#[bench::assertion_miss_forced_cps_4096(args = (84usize), setup = setup)]
#[bench::assertion_miss_selected_4096(args = (85usize), setup = setup)]
#[bench::assertion_hit_forced_cps_4096(args = (86usize), setup = setup)]
#[bench::assertion_hit_selected_4096(args = (87usize), setup = setup)]
#[bench::assertion_dense_forced_cps_4096(args = (88usize), setup = setup)]
#[bench::assertion_dense_selected_4096(args = (89usize), setup = setup)]
#[bench::assertion_miss_forced_cps_65536(args = (90usize), setup = setup)]
#[bench::assertion_miss_selected_65536(args = (91usize), setup = setup)]
#[bench::assertion_hit_forced_cps_65536(args = (92usize), setup = setup)]
#[bench::assertion_hit_selected_65536(args = (93usize), setup = setup)]
#[bench::assertion_dense_forced_cps_65536(args = (94usize), setup = setup)]
#[bench::assertion_dense_selected_65536(args = (95usize), setup = setup)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "the benchmark harness passes owned setup data and measures its destruction"
)]
fn reverse(input: Prepared) -> usize {
    let count = (input.run)(black_box(&input.input));
    assert_eq!(count, input.expected);
    black_box(count)
}

const CASE_IDS: [&str; 96] = [
    "rare_suffix_miss_forced_cps_256",
    "rare_suffix_miss_selected_256",
    "rare_suffix_hit_forced_cps_256",
    "rare_suffix_hit_selected_256",
    "dense_suffix_forced_cps_256",
    "dense_suffix_selected_256",
    "rare_suffix_miss_forced_cps_4096",
    "rare_suffix_miss_selected_4096",
    "rare_suffix_hit_forced_cps_4096",
    "rare_suffix_hit_selected_4096",
    "dense_suffix_forced_cps_4096",
    "dense_suffix_selected_4096",
    "rare_suffix_miss_forced_cps_65536",
    "rare_suffix_miss_selected_65536",
    "rare_suffix_hit_forced_cps_65536",
    "rare_suffix_hit_selected_65536",
    "dense_suffix_forced_cps_65536",
    "dense_suffix_selected_65536",
    "rare_class_miss_forced_cps_256",
    "rare_class_miss_selected_256",
    "rare_class_hit_forced_cps_256",
    "rare_class_hit_selected_256",
    "range_class_miss_forced_cps_256",
    "range_class_miss_selected_256",
    "folded_class_miss_forced_cps_256",
    "folded_class_miss_selected_256",
    "negated_class_miss_forced_cps_256",
    "negated_class_miss_selected_256",
    "dense_class_forced_cps_256",
    "dense_class_selected_256",
    "endz_class_miss_forced_cps_256",
    "endz_class_miss_selected_256",
    "endz_class_hit_forced_cps_256",
    "endz_class_hit_selected_256",
    "endzany_class_miss_forced_cps_256",
    "endzany_class_miss_selected_256",
    "endzany_class_hit_forced_cps_256",
    "endzany_class_hit_selected_256",
    "rare_class_miss_forced_cps_4096",
    "rare_class_miss_selected_4096",
    "rare_class_hit_forced_cps_4096",
    "rare_class_hit_selected_4096",
    "range_class_miss_forced_cps_4096",
    "range_class_miss_selected_4096",
    "folded_class_miss_forced_cps_4096",
    "folded_class_miss_selected_4096",
    "negated_class_miss_forced_cps_4096",
    "negated_class_miss_selected_4096",
    "dense_class_forced_cps_4096",
    "dense_class_selected_4096",
    "endz_class_miss_forced_cps_4096",
    "endz_class_miss_selected_4096",
    "endz_class_hit_forced_cps_4096",
    "endz_class_hit_selected_4096",
    "endzany_class_miss_forced_cps_4096",
    "endzany_class_miss_selected_4096",
    "endzany_class_hit_forced_cps_4096",
    "endzany_class_hit_selected_4096",
    "rare_class_miss_forced_cps_65536",
    "rare_class_miss_selected_65536",
    "rare_class_hit_forced_cps_65536",
    "rare_class_hit_selected_65536",
    "range_class_miss_forced_cps_65536",
    "range_class_miss_selected_65536",
    "folded_class_miss_forced_cps_65536",
    "folded_class_miss_selected_65536",
    "negated_class_miss_forced_cps_65536",
    "negated_class_miss_selected_65536",
    "dense_class_forced_cps_65536",
    "dense_class_selected_65536",
    "endz_class_miss_forced_cps_65536",
    "endz_class_miss_selected_65536",
    "endz_class_hit_forced_cps_65536",
    "endz_class_hit_selected_65536",
    "endzany_class_miss_forced_cps_65536",
    "endzany_class_miss_selected_65536",
    "endzany_class_hit_forced_cps_65536",
    "endzany_class_hit_selected_65536",
    "assertion_miss_forced_cps_256",
    "assertion_miss_selected_256",
    "assertion_hit_forced_cps_256",
    "assertion_hit_selected_256",
    "assertion_dense_forced_cps_256",
    "assertion_dense_selected_256",
    "assertion_miss_forced_cps_4096",
    "assertion_miss_selected_4096",
    "assertion_hit_forced_cps_4096",
    "assertion_hit_selected_4096",
    "assertion_dense_forced_cps_4096",
    "assertion_dense_selected_4096",
    "assertion_miss_forced_cps_65536",
    "assertion_miss_selected_65536",
    "assertion_hit_forced_cps_65536",
    "assertion_hit_selected_65536",
    "assertion_dense_forced_cps_65536",
    "assertion_dense_selected_65536",
];
const REFERENCE_PATTERNS: [Option<(&str, bool)>; 96] = [
    Some(("[a-z]*needle\\z", false)),
    Some(("[a-z]*needle\\z", false)),
    Some(("[a-z]*needle\\z", false)),
    Some(("[a-z]*needle\\z", false)),
    Some(("[a-z]*a\\z", false)),
    Some(("[a-z]*a\\z", false)),
    Some(("[a-z]*needle\\z", false)),
    Some(("[a-z]*needle\\z", false)),
    Some(("[a-z]*needle\\z", false)),
    Some(("[a-z]*needle\\z", false)),
    Some(("[a-z]*a\\z", false)),
    Some(("[a-z]*a\\z", false)),
    Some(("[a-z]*needle\\z", false)),
    Some(("[a-z]*needle\\z", false)),
    Some(("[a-z]*needle\\z", false)),
    Some(("[a-z]*needle\\z", false)),
    Some(("[a-z]*a\\z", false)),
    Some(("[a-z]*a\\z", false)),
    Some(("[a-z]*[Q]\\z", false)),
    Some(("[a-z]*[Q]\\z", false)),
    Some(("[a-z]*[Q]\\z", false)),
    Some(("[a-z]*[Q]\\z", false)),
    Some(("[a-z]*[Q-Z]\\z", false)),
    Some(("[a-z]*[Q-Z]\\z", false)),
    Some(("[a-z]*(?i:[q])\\z", false)),
    Some(("[a-z]*(?i:[q])\\z", false)),
    Some(("[a-z]*[^a-z]\\z", true)),
    Some(("[a-z]*[^a-z]\\z", true)),
    Some(("[a-z]*[a-z]\\z", false)),
    Some(("[a-z]*[a-z]\\z", false)),
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    Some(("[a-z]*[Q]\\z", false)),
    Some(("[a-z]*[Q]\\z", false)),
    Some(("[a-z]*[Q]\\z", false)),
    Some(("[a-z]*[Q]\\z", false)),
    Some(("[a-z]*[Q-Z]\\z", false)),
    Some(("[a-z]*[Q-Z]\\z", false)),
    Some(("[a-z]*(?i:[q])\\z", false)),
    Some(("[a-z]*(?i:[q])\\z", false)),
    Some(("[a-z]*[^a-z]\\z", true)),
    Some(("[a-z]*[^a-z]\\z", true)),
    Some(("[a-z]*[a-z]\\z", false)),
    Some(("[a-z]*[a-z]\\z", false)),
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    Some(("[a-z]*[Q]\\z", false)),
    Some(("[a-z]*[Q]\\z", false)),
    Some(("[a-z]*[Q]\\z", false)),
    Some(("[a-z]*[Q]\\z", false)),
    Some(("[a-z]*[Q-Z]\\z", false)),
    Some(("[a-z]*[Q-Z]\\z", false)),
    Some(("[a-z]*(?i:[q])\\z", false)),
    Some(("[a-z]*(?i:[q])\\z", false)),
    Some(("[a-z]*[^a-z]\\z", true)),
    Some(("[a-z]*[^a-z]\\z", true)),
    Some(("[a-z]*[a-z]\\z", false)),
    Some(("[a-z]*[a-z]\\z", false)),
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
];
const COMPETITIVE_INDICES: [usize; 54] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 58, 59, 60, 61, 62, 63, 64, 65,
    66, 67, 68, 69,
];

enum ReverseReference {
    Text(regex::Regex),
    Bytes(regex::bytes::Regex),
}
impl ReverseReference {
    fn count(&self, text: &str) -> usize {
        match self {
            Self::Text(reference) => reference.find_iter(text).count(),
            Self::Bytes(reference) => reference.find_iter(text.as_bytes()).count(),
        }
    }
}
struct CompetitiveReverseInput {
    reference: &'static ReverseReference,
    text: String,
    expected: usize,
}
fn setup_competitive(index: usize) -> CompetitiveReverseInput {
    static REFERENCES: OnceLock<Vec<OnceLock<ReverseReference>>> = OnceLock::new();
    let prepared = setup(index);
    record_instruction_label(
        "reverse_competitive",
        &format!("{}_competitive", CASE_IDS[index]),
        CASES[index].name,
    );
    let reference = REFERENCES.get_or_init(|| CASES.iter().map(|_| OnceLock::new()).collect())
        [index]
        .get_or_init(|| {
            let (pattern, bytes) =
                REFERENCE_PATTERNS[index].expect("Rust reverse case has a competitive pattern");
            if bytes {
                ReverseReference::Bytes(
                    regex::bytes::RegexBuilder::new(pattern)
                        .unicode(false)
                        .build()
                        .expect("competitive byte reverse pattern compiles"),
                )
            } else {
                ReverseReference::Text(
                    regex::Regex::new(pattern).expect("competitive reverse pattern compiles"),
                )
            }
        });
    assert_eq!(
        reference.count(&prepared.input),
        prepared.expected,
        "{}",
        CASES[index].name
    );
    CompetitiveReverseInput {
        reference,
        text: prepared.input,
        expected: prepared.expected,
    }
}

#[metabench::benchmark(REVERSE_COMPETITIVE, "reverse_plans", "count")]
#[bench::rare_suffix_miss_forced_cps_256_competitive(args = (0usize), setup = setup_competitive)]
#[bench::rare_suffix_miss_selected_256_competitive(args = (1usize), setup = setup_competitive)]
#[bench::rare_suffix_hit_forced_cps_256_competitive(args = (2usize), setup = setup_competitive)]
#[bench::rare_suffix_hit_selected_256_competitive(args = (3usize), setup = setup_competitive)]
#[bench::dense_suffix_forced_cps_256_competitive(args = (4usize), setup = setup_competitive)]
#[bench::dense_suffix_selected_256_competitive(args = (5usize), setup = setup_competitive)]
#[bench::rare_suffix_miss_forced_cps_4096_competitive(args = (6usize), setup = setup_competitive)]
#[bench::rare_suffix_miss_selected_4096_competitive(args = (7usize), setup = setup_competitive)]
#[bench::rare_suffix_hit_forced_cps_4096_competitive(args = (8usize), setup = setup_competitive)]
#[bench::rare_suffix_hit_selected_4096_competitive(args = (9usize), setup = setup_competitive)]
#[bench::dense_suffix_forced_cps_4096_competitive(args = (10usize), setup = setup_competitive)]
#[bench::dense_suffix_selected_4096_competitive(args = (11usize), setup = setup_competitive)]
#[bench::rare_suffix_miss_forced_cps_65536_competitive(args = (12usize), setup = setup_competitive)]
#[bench::rare_suffix_miss_selected_65536_competitive(args = (13usize), setup = setup_competitive)]
#[bench::rare_suffix_hit_forced_cps_65536_competitive(args = (14usize), setup = setup_competitive)]
#[bench::rare_suffix_hit_selected_65536_competitive(args = (15usize), setup = setup_competitive)]
#[bench::dense_suffix_forced_cps_65536_competitive(args = (16usize), setup = setup_competitive)]
#[bench::dense_suffix_selected_65536_competitive(args = (17usize), setup = setup_competitive)]
#[bench::rare_class_miss_forced_cps_256_competitive(args = (18usize), setup = setup_competitive)]
#[bench::rare_class_miss_selected_256_competitive(args = (19usize), setup = setup_competitive)]
#[bench::rare_class_hit_forced_cps_256_competitive(args = (20usize), setup = setup_competitive)]
#[bench::rare_class_hit_selected_256_competitive(args = (21usize), setup = setup_competitive)]
#[bench::range_class_miss_forced_cps_256_competitive(args = (22usize), setup = setup_competitive)]
#[bench::range_class_miss_selected_256_competitive(args = (23usize), setup = setup_competitive)]
#[bench::folded_class_miss_forced_cps_256_competitive(args = (24usize), setup = setup_competitive)]
#[bench::folded_class_miss_selected_256_competitive(args = (25usize), setup = setup_competitive)]
#[bench::negated_class_miss_forced_cps_256_competitive(args = (26usize), setup = setup_competitive)]
#[bench::negated_class_miss_selected_256_competitive(args = (27usize), setup = setup_competitive)]
#[bench::dense_class_forced_cps_256_competitive(args = (28usize), setup = setup_competitive)]
#[bench::dense_class_selected_256_competitive(args = (29usize), setup = setup_competitive)]
#[bench::rare_class_miss_forced_cps_4096_competitive(args = (38usize), setup = setup_competitive)]
#[bench::rare_class_miss_selected_4096_competitive(args = (39usize), setup = setup_competitive)]
#[bench::rare_class_hit_forced_cps_4096_competitive(args = (40usize), setup = setup_competitive)]
#[bench::rare_class_hit_selected_4096_competitive(args = (41usize), setup = setup_competitive)]
#[bench::range_class_miss_forced_cps_4096_competitive(args = (42usize), setup = setup_competitive)]
#[bench::range_class_miss_selected_4096_competitive(args = (43usize), setup = setup_competitive)]
#[bench::folded_class_miss_forced_cps_4096_competitive(args = (44usize), setup = setup_competitive)]
#[bench::folded_class_miss_selected_4096_competitive(args = (45usize), setup = setup_competitive)]
#[bench::negated_class_miss_forced_cps_4096_competitive(args = (46usize), setup = setup_competitive)]
#[bench::negated_class_miss_selected_4096_competitive(args = (47usize), setup = setup_competitive)]
#[bench::dense_class_forced_cps_4096_competitive(args = (48usize), setup = setup_competitive)]
#[bench::dense_class_selected_4096_competitive(args = (49usize), setup = setup_competitive)]
#[bench::rare_class_miss_forced_cps_65536_competitive(args = (58usize), setup = setup_competitive)]
#[bench::rare_class_miss_selected_65536_competitive(args = (59usize), setup = setup_competitive)]
#[bench::rare_class_hit_forced_cps_65536_competitive(args = (60usize), setup = setup_competitive)]
#[bench::rare_class_hit_selected_65536_competitive(args = (61usize), setup = setup_competitive)]
#[bench::range_class_miss_forced_cps_65536_competitive(args = (62usize), setup = setup_competitive)]
#[bench::range_class_miss_selected_65536_competitive(args = (63usize), setup = setup_competitive)]
#[bench::folded_class_miss_forced_cps_65536_competitive(args = (64usize), setup = setup_competitive)]
#[bench::folded_class_miss_selected_65536_competitive(args = (65usize), setup = setup_competitive)]
#[bench::negated_class_miss_forced_cps_65536_competitive(args = (66usize), setup = setup_competitive)]
#[bench::negated_class_miss_selected_65536_competitive(args = (67usize), setup = setup_competitive)]
#[bench::dense_class_forced_cps_65536_competitive(args = (68usize), setup = setup_competitive)]
#[bench::dense_class_selected_65536_competitive(args = (69usize), setup = setup_competitive)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "the benchmark harness passes owned setup data and measures its destruction"
)]
fn reverse_competitive(input: CompetitiveReverseInput) -> usize {
    let count = input.reference.count(black_box(&input.text));
    assert_eq!(count, input.expected);
    black_box(count)
}

fn criterion_benchmarks(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group(REVERSE.group_name());
    group.sample_size(20);
    group.warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));
    for (index, &case_id) in CASE_IDS.iter().enumerate() {
        group.bench_function(
            BenchmarkId::new(REVERSE.benchmark_name(), case_id),
            |bencher| bencher.iter_batched(|| setup(index), reverse, BatchSize::PerIteration),
        );
    }
    for &index in &COMPETITIVE_INDICES {
        group.bench_function(
            BenchmarkId::new(
                REVERSE_COMPETITIVE.benchmark_name(),
                format!("{}_competitive", CASE_IDS[index]),
            ),
            |bencher| {
                bencher.iter_batched(
                    || setup_competitive(index),
                    reverse_competitive,
                    BatchSize::PerIteration,
                );
            },
        );
    }
    group.finish();
}

metabench::main!(
    criterion = criterion_benchmarks,
    gungraun = {
        config = instruction_config();
    },
    groups = {
        REVERSE_PLANS { benchmarks = [REVERSE, REVERSE_COMPETITIVE], },
    },
);
