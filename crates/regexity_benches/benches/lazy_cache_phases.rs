#![allow(
    missing_docs,
    missing_debug_implementations,
    dead_code,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use regexity::{Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexBuilder, dialect::Dialect};
use std::env;
use std::hint::black_box;
use std::sync::OnceLock;

include!("support/gungraun_config.rs");

const PATTERN: &str = r"[01]*1[01]{9}\z";
regex!(
    BinaryLazy,
    r"[01]*1[01]{9}\z",
    dialect = Rust,
    force_backend = LazyDfa
);
regex!(
    BinaryNative,
    r"[01]*1[01]{9}\z",
    dialect = Rust,
    force_backend = Nfa
);
regex!(BinaryOrdinary, r"[01]*1[01]{9}\z", dialect = Rust);
struct Input {
    count: fn(&str) -> usize,
    text: String,
}

fn setup(index: usize) -> &'static Input {
    static INPUTS: [OnceLock<Input>; 18] = [const { OnceLock::new() }; 18];
    INPUTS[index].get_or_init(|| prepare(index))
}

fn prepare(index: usize) -> Input {
    let count: fn(&str) -> usize = match index / 6 {
        0 => |text| BinaryLazy.count(text),
        1 => |text| BinaryNative.count(text),
        2 => |text| BinaryOrdinary.count(text),
        _ => panic!("unknown case {index}"),
    };
    let phase = index % 6;
    let mut seed = 0x1234_5678_u32;
    let cold: String = (0..8192)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            if seed & 1 == 0 { '0' } else { '1' }
        })
        .collect();
    let hot = "0".repeat(8192);
    let text = match phase {
        0 => hot,
        1 => cold,
        2 => cold + &hot,
        3 => hot + &cold,
        4 => cold[..128].to_owned(),
        5 => cold[..512].to_owned(),
        _ => unreachable!(),
    };
    let reference = regex::Regex::new(PATTERN).unwrap();
    assert_eq!(count(&text), reference.find_iter(&text).count());
    Input { count, text }
}

#[metabench::benchmark(PHASES, "lazy", "phases")]
#[bench::lazy_hot(args = (0usize), setup = setup)]
#[bench::lazy_cold(args = (1usize), setup = setup)]
#[bench::lazy_cold_hot(args = (2usize), setup = setup)]
#[bench::lazy_hot_cold(args = (3usize), setup = setup)]
#[bench::lazy_128(args = (4usize), setup = setup)]
#[bench::lazy_512(args = (5usize), setup = setup)]
#[bench::native_hot(args = (6usize), setup = setup)]
#[bench::native_cold(args = (7usize), setup = setup)]
#[bench::native_cold_hot(args = (8usize), setup = setup)]
#[bench::native_hot_cold(args = (9usize), setup = setup)]
#[bench::native_128(args = (10usize), setup = setup)]
#[bench::native_512(args = (11usize), setup = setup)]
#[bench::ordinary_hot(args = (12usize), setup = setup)]
#[bench::ordinary_cold(args = (13usize), setup = setup)]
#[bench::ordinary_cold_hot(args = (14usize), setup = setup)]
#[bench::ordinary_hot_cold(args = (15usize), setup = setup)]
#[bench::ordinary_128(args = (16usize), setup = setup)]
#[bench::ordinary_512(args = (17usize), setup = setup)]
fn count(input: &'static Input) -> usize {
    (input.count)(black_box(&input.text))
}

fn no_timing(_: &mut criterion::Criterion) {
    panic!("use --gungraun: this target measures only instruction counts");
}

mod runner {
    use super::*;
    metabench::main!(
        criterion = no_timing,
        gungraun = {
            config = instruction_config();
        },
        benchmarks = [PHASES]
    );
    pub(super) fn run() {
        main();
    }
}

fn main() {
    if env::args().nth(1).as_deref() == Some("--plans") {
        for backend in [PlanBackend::LazyDfa, PlanBackend::Nfa] {
            let facts = RegexBuilder::new("Binary", PATTERN)
                .dialect(Dialect::Rust)
                .force_backend(backend)
                .codegen_facts()
                .unwrap();
            assert_eq!(facts.backends.chosen, backend);
            println!("{backend:?}:\n{facts:#?}");
        }
    } else {
        runner::run();
    }
}
