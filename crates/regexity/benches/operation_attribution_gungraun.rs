#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    reason = "benchmark harness"
)]

use std::hint::black_box;

use gungraun::prelude::*;
use regexity::{Push, Pushable, Regex, regex};

include!("gungraun_config.rs");

const ITERATIONS: usize = 1_024;
const HAYSTACK: &str = "abcdefgh";
const OUTPUT_ITERATIONS: usize = 128;
const SPARSE_SHORT: &str = "xxxxxxxxxxxxxxxxabxxxxxxxxxxxxxxxx";
const DENSE_SHORT: &str = "abababababababababababababababab";
const SPARSE_LONG: &str = concat!(
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxabxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
    "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
);
const DENSE_LONG: &str = concat!(
    "abababababababababababababababababababababababababababababababab",
    "abababababababababababababababababababababababababababababababab",
    "abababababababababababababababababababababababababababababababab",
    "abababababababababababababababababababababababababababababababab",
);

regex!(
    Inherited,
    r"\A(a)(b)(c)(d)(e)(f)(g)(h)",
    force_backend = OnePass
);
// Eight groups is the coefficient-fit cell. The smaller direct one-pass
// programs below are held out and must select the measured winner unchanged.
regex!(Selected, r"\A(a)(b)(c)(d)(e)(f)(g)(h)");
regex!(Heldout2OnePass, r"\A(a)(b)", force_backend = OnePass);
regex!(Selected2, r"\A(a)(b)");
regex!(Heldout4OnePass, r"\A(a)(b)(c)(d)", force_backend = OnePass);
regex!(Selected4, r"\A(a)(b)(c)(d)");
regex!(InheritedOutput, r"(ab)", force_backend = OnePass);
regex!(SelectedOutput, r"(ab)");
regex!(InheritedEmpty, r"()", force_backend = OnePass);
regex!(SelectedEmpty, r"()");
regex!(SingleAnchored, r"\A(?:ab|a)b");
regex!(SinglePush, r"(ab)", push);

#[library_benchmark]
fn inherited_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Inherited.is_match(black_box(HAYSTACK))))
        .sum()
}

#[library_benchmark]
fn selected_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Selected.is_match(black_box(HAYSTACK))))
        .sum()
}

#[library_benchmark]
fn heldout_2_onepass_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Heldout2OnePass.is_match(black_box("ab"))))
        .sum()
}

#[library_benchmark]
fn heldout_2_selected_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Selected2.is_match(black_box("ab"))))
        .sum()
}

#[library_benchmark]
fn heldout_4_onepass_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Heldout4OnePass.is_match(black_box("abcd"))))
        .sum()
}

#[library_benchmark]
fn heldout_4_selected_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Selected4.is_match(black_box("abcd"))))
        .sum()
}

#[library_benchmark]
fn inherited_find() -> usize {
    (0..ITERATIONS)
        .map(|_| Inherited.find(black_box(HAYSTACK)).map_or(0, |m| m.end()))
        .sum()
}

#[library_benchmark]
fn selected_find() -> usize {
    (0..ITERATIONS)
        .map(|_| Selected.find(black_box(HAYSTACK)).map_or(0, |m| m.end()))
        .sum()
}

#[library_benchmark]
fn inherited_captures() -> usize {
    (0..ITERATIONS)
        .map(|_| {
            Inherited
                .captures(black_box(HAYSTACK))
                .map_or(0, |captures| captures.get(1).map_or(0, |m| m.len()))
        })
        .sum()
}

#[library_benchmark]
fn selected_captures() -> usize {
    (0..ITERATIONS)
        .map(|_| {
            Selected
                .captures(black_box(HAYSTACK))
                .map_or(0, |captures| captures.get(1).map_or(0, |m| m.len()))
        })
        .sum()
}

#[library_benchmark]
fn single_eligible_anchored_is_match_at() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(SingleAnchored.is_match_at(black_box(HAYSTACK), 0)))
        .sum()
}

#[library_benchmark]
fn delegated_push_find() -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            let mut push = SinglePush::pusher();
            let mut matches = 0usize;
            push.push(black_box("xxxxabxxxx"), |_| matches += 1);
            push.push(black_box("xxxxabxxxx"), |_| matches += 1);
            push.finish(|_| matches += 1);
            matches
        })
        .sum()
}

macro_rules! replacement_case {
    ($name:ident, $matcher:ident, $haystack:expr, $replacement:expr) => {
        #[library_benchmark]
        fn $name() -> usize {
            (0..OUTPUT_ITERATIONS)
                .map(|_| {
                    $matcher
                        .replace_all(black_box($haystack), black_box($replacement))
                        .len()
                })
                .sum()
        }
    };
}

macro_rules! split_case {
    ($name:ident, $matcher:ident, $haystack:expr) => {
        #[library_benchmark]
        fn $name() -> usize {
            (0..OUTPUT_ITERATIONS)
                .map(|_| {
                    $matcher
                        .split(black_box($haystack))
                        .map(str::len)
                        .sum::<usize>()
                })
                .sum()
        }
    };
}

macro_rules! splitn_case {
    ($name:ident, $matcher:ident, $haystack:expr, $limit:expr) => {
        #[library_benchmark]
        fn $name() -> usize {
            (0..OUTPUT_ITERATIONS)
                .map(|_| {
                    $matcher
                        .splitn(black_box($haystack), black_box($limit))
                        .map(str::len)
                        .sum::<usize>()
                })
                .sum()
        }
    };
}

replacement_case!(
    inherited_replace_sparse_short,
    InheritedOutput,
    SPARSE_SHORT,
    "xy"
);
replacement_case!(
    selected_replace_sparse_short,
    SelectedOutput,
    SPARSE_SHORT,
    "xy"
);
replacement_case!(
    inherited_replace_dense_long,
    InheritedOutput,
    DENSE_LONG,
    "xy"
);
replacement_case!(
    selected_replace_dense_long,
    SelectedOutput,
    DENSE_LONG,
    "xy"
);
replacement_case!(
    inherited_replace_captures_sparse_long,
    InheritedOutput,
    SPARSE_LONG,
    "$1$1"
);
replacement_case!(
    selected_replace_captures_sparse_long,
    SelectedOutput,
    SPARSE_LONG,
    "$1$1"
);
replacement_case!(
    inherited_replace_captures_dense_short,
    InheritedOutput,
    DENSE_SHORT,
    "$1$1"
);
replacement_case!(
    selected_replace_captures_dense_short,
    SelectedOutput,
    DENSE_SHORT,
    "$1$1"
);
replacement_case!(inherited_replace_empty, InheritedEmpty, SPARSE_SHORT, "-");
replacement_case!(selected_replace_empty, SelectedEmpty, SPARSE_SHORT, "-");

split_case!(inherited_split_sparse_long, InheritedOutput, SPARSE_LONG);
split_case!(selected_split_sparse_long, SelectedOutput, SPARSE_LONG);
split_case!(inherited_split_dense_short, InheritedOutput, DENSE_SHORT);
split_case!(selected_split_dense_short, SelectedOutput, DENSE_SHORT);
split_case!(inherited_split_empty, InheritedEmpty, SPARSE_SHORT);
split_case!(selected_split_empty, SelectedEmpty, SPARSE_SHORT);
splitn_case!(
    inherited_splitn_dense_long_limit_2,
    InheritedOutput,
    DENSE_LONG,
    2
);
splitn_case!(
    selected_splitn_dense_long_limit_2,
    SelectedOutput,
    DENSE_LONG,
    2
);
splitn_case!(
    inherited_splitn_dense_long_limit_32,
    InheritedOutput,
    DENSE_LONG,
    32
);
splitn_case!(
    selected_splitn_dense_long_limit_32,
    SelectedOutput,
    DENSE_LONG,
    32
);

library_benchmark_group!(
    name = operation_attribution;
    benchmarks =
        inherited_is_match,
        selected_is_match,
        heldout_2_onepass_is_match,
        heldout_2_selected_is_match,
        heldout_4_onepass_is_match,
        heldout_4_selected_is_match,
        inherited_find,
        selected_find,
        inherited_captures,
        selected_captures,
        single_eligible_anchored_is_match_at,
        delegated_push_find,
        inherited_replace_sparse_short,
        selected_replace_sparse_short,
        inherited_replace_dense_long,
        selected_replace_dense_long,
        inherited_replace_captures_sparse_long,
        selected_replace_captures_sparse_long,
        inherited_replace_captures_dense_short,
        selected_replace_captures_dense_short,
        inherited_replace_empty,
        selected_replace_empty,
        inherited_split_sparse_long,
        selected_split_sparse_long,
        inherited_split_dense_short,
        selected_split_dense_short,
        inherited_split_empty,
        selected_split_empty,
        inherited_splitn_dense_long_limit_2,
        selected_splitn_dense_long_limit_2,
        inherited_splitn_dense_long_limit_32,
        selected_splitn_dense_long_limit_32
);
main!(
    config = instruction_config(),
    library_benchmark_groups = operation_attribution
);
