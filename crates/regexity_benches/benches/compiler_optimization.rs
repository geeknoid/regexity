#![allow(
    missing_docs,
    missing_debug_implementations,
    dead_code,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use std::fmt::Write as _;
use std::hint::black_box;

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{PlanBackend, RegexBatchBuilder, RegexBuilder};

include!("support/gungraun_config.rs");

struct Input {
    members: Vec<RegexBuilder>,
    consumer: Consumer,
}

#[derive(Clone, Copy)]
enum Consumer {
    Build,
    Reporting,
    Facts,
    Batch,
    Sequence,
}

#[expect(
    clippy::too_many_lines,
    reason = "the benchmark selector keeps its complete workload matrix together"
)]
fn setup(index: usize) -> Input {
    let (pattern, backend, consumer, members) = match index {
        0..=2 => (
            r"(a|bc)+z".to_owned(),
            Some(PlanBackend::Nfa),
            consumer(index),
            1,
        ),
        3..=5 => (
            r"([a-z]+):([0-9]+)$".to_owned(),
            Some(PlanBackend::OnePass),
            consumer(index),
            1,
        ),
        6..=8 => (
            r"([a-z]+)END\z".to_owned(),
            Some(PlanBackend::Reverse),
            consumer(index),
            1,
        ),
        9 => (r"(?:a|aa){16,32}b".to_owned(), None, Consumer::Batch, 2),
        10 => (r"(?:a|aa){16,32}b".to_owned(), None, Consumer::Batch, 16),
        11 => (r"needle".to_owned(), None, Consumer::Batch, 16),
        12 | 13 => (
            (r"([ab]*c)".repeat(if index == 12 { 16 } else { 64 }) + "z"),
            Some(PlanBackend::Cps),
            Consumer::Build,
            1,
        ),
        14 | 15 => (
            (0..if index == 14 { 9 } else { 32 })
                .map(|i| format!("{}-{i:02}-end", "prefix".repeat(32)))
                .collect::<Vec<_>>()
                .join("|"),
            None,
            Consumer::Build,
            1,
        ),
        16 | 17 => (
            (0..if index == 16 { 9 } else { 32 })
                .map(|i| format!("{i:02}-{}-end", "suffix".repeat(32)))
                .collect::<Vec<_>>()
                .join("|"),
            None,
            Consumer::Build,
            1,
        ),
        18 | 19 => (
            format!("(?i)[a-z]{{{}}}", if index == 18 { 8 } else { 64 }),
            None,
            Consumer::Build,
            1,
        ),
        20 | 21 => (
            format!(
                "(?i)[\\u{{100}}-\\u{{700}}]{{{}}}",
                if index == 20 { 2 } else { 8 }
            ),
            None,
            Consumer::Build,
            1,
        ),
        22 | 23 => (
            r"\p{Greek}\p{Lu}".repeat(if index == 22 { 4 } else { 16 }),
            None,
            Consumer::Build,
            1,
        ),
        24 | 25 => (
            format!("(?:([ab]?)){{{},}}z", if index == 24 { 2 } else { 8 }),
            Some(PlanBackend::Nfa),
            Consumer::Build,
            1,
        ),
        26 | 27 => (
            format!(
                "(?:[\\p{{Greek}}\\p{{L}}]){{{}}}z",
                if index == 26 { 4 } else { 16 }
            ),
            Some(PlanBackend::Nfa),
            Consumer::Build,
            1,
        ),
        28 | 29 => (
            format!(
                "(?:a|aa){{{},{}}}b",
                if index == 28 { 4 } else { 16 },
                if index == 28 { 8 } else { 32 }
            ),
            Some(PlanBackend::Dfa),
            Consumer::Build,
            1,
        ),
        30 | 31 => (
            format!("^({})$", "abc".repeat(if index == 30 { 16 } else { 1024 })),
            None,
            Consumer::Build,
            1,
        ),
        32 | 33 => (
            format!("^({})$", "αβγ".repeat(if index == 32 { 16 } else { 1024 })),
            None,
            Consumer::Build,
            1,
        ),
        34 | 35 => (
            (0..if index == 34 { 8 } else { 32 })
                .map(|i| format!(r"[a-z]+\d+_{i}"))
                .collect::<Vec<_>>()
                .join("|"),
            None,
            Consumer::Build,
            1,
        ),
        36 => (r"needle".to_owned(), None, Consumer::Batch, 64),
        37 | 38 => (
            r"[a-z&&[^aeiou]]".to_owned(),
            Some(PlanBackend::Dfa),
            Consumer::Build,
            1,
        ),
        39 | 40 => (
            r"(?i)[\p{Lu}]".to_owned(),
            Some(PlanBackend::Dfa),
            Consumer::Build,
            1,
        ),
        41 | 42 => (
            r"[a-z&&[^a]]".to_owned(),
            Some(PlanBackend::Dfa),
            Consumer::Sequence,
            26,
        ),
        43 => (
            r"abc\Z".to_owned(),
            Some(PlanBackend::Dfa),
            Consumer::Build,
            1,
        ),
        44 => (
            r"(?:a|b)*a(?:a|b){20}".to_owned(),
            Some(PlanBackend::Dfa),
            Consumer::Build,
            1,
        ),
        _ => panic!("unknown compiler case {index}"),
    };
    let _ = RegexBuilder::new("Warm", "warm").build().unwrap();
    let members: Vec<_> = (0..members)
        .map(|member| {
            let mut pattern = pattern.clone();
            if matches!(index, 11 | 36) {
                write!(pattern, "{member:03}").expect("writing to a String cannot fail");
            }
            if matches!(index, 41 | 42) {
                let excluded = char::from(b'a' + u8::try_from(member).unwrap());
                pattern = format!("[a-z&&[^{excluded}]]");
            }
            let dialect = if index == 43 {
                Dialect::Pcre
            } else {
                Dialect::Rust
            };
            let mut builder =
                RegexBuilder::new(format!("Member{member}"), pattern).dialect(dialect);
            if let Some(backend) = backend {
                builder = builder.force_backend(backend);
            }
            builder
        })
        .collect();
    if matches!(index, 38 | 40 | 42) {
        for member in &members {
            black_box(member.build().unwrap());
        }
    }
    Input { members, consumer }
}

fn consumer(index: usize) -> Consumer {
    match index % 3 {
        0 => Consumer::Build,
        1 => Consumer::Reporting,
        _ => Consumer::Facts,
    }
}

#[metabench::benchmark(COMPILER, "compiler", "optimization")]
#[bench::nfa_build(args = (0usize), setup = setup)]
#[bench::nfa_reporting(args = (1usize), setup = setup)]
#[bench::nfa_facts(args = (2usize), setup = setup)]
#[bench::onepass_build(args = (3usize), setup = setup)]
#[bench::onepass_reporting(args = (4usize), setup = setup)]
#[bench::onepass_facts(args = (5usize), setup = setup)]
#[bench::reverse_build(args = (6usize), setup = setup)]
#[bench::reverse_reporting(args = (7usize), setup = setup)]
#[bench::reverse_facts(args = (8usize), setup = setup)]
#[bench::batch_duplicate_2(args = (9usize), setup = setup)]
#[bench::batch_duplicate_16(args = (10usize), setup = setup)]
#[bench::batch_unique_16(args = (11usize), setup = setup)]
#[bench::follow_16(args = (12usize), setup = setup)]
#[bench::follow_64(args = (13usize), setup = setup)]
#[bench::prefix_shared_9(args = (14usize), setup = setup)]
#[bench::prefix_shared_32(args = (15usize), setup = setup)]
#[bench::prefix_distinct_9(args = (16usize), setup = setup)]
#[bench::prefix_distinct_32(args = (17usize), setup = setup)]
#[bench::fold_ascii_8(args = (18usize), setup = setup)]
#[bench::fold_ascii_64(args = (19usize), setup = setup)]
#[bench::fold_unicode_2(args = (20usize), setup = setup)]
#[bench::fold_unicode_8(args = (21usize), setup = setup)]
#[bench::properties_4(args = (22usize), setup = setup)]
#[bench::properties_16(args = (23usize), setup = setup)]
#[bench::nullable_2(args = (24usize), setup = setup)]
#[bench::nullable_8(args = (25usize), setup = setup)]
#[bench::class_encoding_4(args = (26usize), setup = setup)]
#[bench::class_encoding_16(args = (27usize), setup = setup)]
#[bench::dfa_4(args = (28usize), setup = setup)]
#[bench::dfa_16(args = (29usize), setup = setup)]
#[bench::ascii_16(args = (30usize), setup = setup)]
#[bench::ascii_1024(args = (31usize), setup = setup)]
#[bench::unicode_16(args = (32usize), setup = setup)]
#[bench::unicode_1024(args = (33usize), setup = setup)]
#[bench::requirements_8(args = (34usize), setup = setup)]
#[bench::requirements_32(args = (35usize), setup = setup)]
#[bench::batch_unique_64(args = (36usize), setup = setup)]
#[bench::range_memo_cold(args = (37usize), setup = setup)]
#[bench::range_memo_warm(args = (38usize), setup = setup)]
#[bench::folded_memo_cold(args = (39usize), setup = setup)]
#[bench::folded_memo_warm(args = (40usize), setup = setup)]
#[bench::range_pool_cold(args = (41usize), setup = setup)]
#[bench::range_pool_warm(args = (42usize), setup = setup)]
#[bench::dfa_shape_decline(args = (43usize), setup = setup)]
#[bench::dfa_size_decline(args = (44usize), setup = setup)]
fn compile(input: Input) -> proc_macro2::TokenStream {
    let input = black_box(input);
    match input.consumer {
        Consumer::Build => black_box(input.members[0].build().unwrap()),
        Consumer::Reporting => {
            let (tokens, facts) = input.members[0].build_reporting().unwrap();
            black_box(facts);
            black_box(tokens)
        }
        Consumer::Facts => {
            black_box(input.members[0].codegen_facts().unwrap());
            proc_macro2::TokenStream::new()
        }
        Consumer::Batch => black_box(
            RegexBatchBuilder::new()
                .members(input.members)
                .build()
                .unwrap(),
        ),
        Consumer::Sequence => {
            for member in input.members {
                black_box(member.build().unwrap());
            }
            proc_macro2::TokenStream::new()
        }
    }
}

fn instruction_only(_: &mut criterion::Criterion) {
    panic!("compiler optimization benchmarks require --gungraun (Callgrind instruction counts)");
}

metabench::main!(
    criterion = instruction_only,
    gungraun = {
        config = instruction_config();
    },
    benchmarks = [COMPILER],
);
