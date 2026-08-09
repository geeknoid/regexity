#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    reason = "benchmark harness"
)]

use std::hint::black_box;

use gungraun::prelude::*;
use regexity::{Regex, regex};

include!("gungraun_config.rs");
include!("instruction_label.rs");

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
    record_instruction_label("reverse", &format!("cases_{index}"), case.name);
    let input = match case.kind {
        InputKind::RareMiss | InputKind::Dense => "a".repeat(case.len),
        InputKind::RareHit => {
            let mut input = "a".repeat(case.len - "needle".len());
            input.push_str("needle");
            input
        }
        InputKind::ClassMiss => "a".repeat(case.len),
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
        InputKind::AssertionMiss => "a".repeat(case.len),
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

#[library_benchmark]
#[benches::cases(iter = 0..CASES.len(), setup = setup)]
fn reverse(input: Prepared) -> usize {
    let count = (input.run)(black_box(&input.input));
    assert_eq!(count, input.expected);
    black_box(count)
}

library_benchmark_group!(name = reverse_plans, benchmarks = reverse);
main!(
    config = instruction_config(),
    library_benchmark_groups = reverse_plans
);
