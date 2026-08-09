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
// Forced-Dfa is_match probes exist only to measure the real per-state
// instruction cost of the DFA path at each group count, so the setup-cost
// calibration constants in `emit/plan/calibration.rs` can be fit from
// measured data rather than guessed. Not part of the selected/inherited
// comparison pairs above.
regex!(Dfa1, r"\A(a)", force_backend = Dfa);
regex!(OnePass1, r"\A(a)", force_backend = OnePass);
regex!(Dfa2, r"\A(a)(b)", force_backend = Dfa);
regex!(Dfa3, r"\A(a)(b)(c)", force_backend = Dfa);
regex!(OnePass3, r"\A(a)(b)(c)", force_backend = OnePass);
regex!(Dfa4, r"\A(a)(b)(c)(d)", force_backend = Dfa);
regex!(Dfa5, r"\A(a)(b)(c)(d)(e)", force_backend = Dfa);
regex!(OnePass5, r"\A(a)(b)(c)(d)(e)", force_backend = OnePass);
regex!(Dfa6, r"\A(a)(b)(c)(d)(e)(f)", force_backend = Dfa);
regex!(OnePass6, r"\A(a)(b)(c)(d)(e)(f)", force_backend = OnePass);
regex!(Dfa7, r"\A(a)(b)(c)(d)(e)(f)(g)", force_backend = Dfa);
regex!(
    OnePass7,
    r"\A(a)(b)(c)(d)(e)(f)(g)",
    force_backend = OnePass
);
regex!(Dfa8, r"\A(a)(b)(c)(d)(e)(f)(g)(h)", force_backend = Dfa);
// A second pattern *shape* -- character-class captures instead of fixed
// literal bytes -- at the identical `onepass_states` progression (verified
// via a cheap `RegexBuilder::build_reporting()` probe: `[a-z]` capture
// chains produce the exact same `states = groups + 4` curve as the literal
// chains above, 5 through 13 for 1 through 9 groups). This tests whether
// the 8-group DFA/OnePass tie-then-cliff found for literal chains (see
// PERF-PLAN.md's sixth finding) is a property of the *state count* alone,
// or specific to literal-byte transitions.
regex!(DfaClass1, r"\A([a-z])", force_backend = Dfa);
regex!(OnePassClass1, r"\A([a-z])", force_backend = OnePass);
regex!(DfaClass2, r"\A([a-z])([a-z])", force_backend = Dfa);
regex!(OnePassClass2, r"\A([a-z])([a-z])", force_backend = OnePass);
regex!(DfaClass3, r"\A([a-z])([a-z])([a-z])", force_backend = Dfa);
regex!(
    OnePassClass3,
    r"\A([a-z])([a-z])([a-z])",
    force_backend = OnePass
);
regex!(
    DfaClass4,
    r"\A([a-z])([a-z])([a-z])([a-z])",
    force_backend = Dfa
);
regex!(
    OnePassClass4,
    r"\A([a-z])([a-z])([a-z])([a-z])",
    force_backend = OnePass
);
regex!(
    DfaClass5,
    r"\A([a-z])([a-z])([a-z])([a-z])([a-z])",
    force_backend = Dfa
);
regex!(
    OnePassClass5,
    r"\A([a-z])([a-z])([a-z])([a-z])([a-z])",
    force_backend = OnePass
);
regex!(
    DfaClass6,
    r"\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])",
    force_backend = Dfa
);
regex!(
    OnePassClass6,
    r"\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])",
    force_backend = OnePass
);
regex!(
    DfaClass7,
    r"\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])",
    force_backend = Dfa
);
regex!(
    OnePassClass7,
    r"\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])",
    force_backend = OnePass
);
regex!(
    DfaClass8,
    r"\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])",
    force_backend = Dfa
);
regex!(
    OnePassClass8,
    r"\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])",
    force_backend = OnePass
);
regex!(
    DfaClass9,
    r"\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])",
    force_backend = Dfa
);
regex!(
    OnePassClass9,
    r"\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])",
    force_backend = OnePass
);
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
fn dfa_2_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa2.is_match(black_box("ab"))))
        .sum()
}

#[library_benchmark]
fn dfa_4_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa4.is_match(black_box("abcd"))))
        .sum()
}

#[library_benchmark]
fn dfa_8_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa8.is_match(black_box(HAYSTACK))))
        .sum()
}

#[library_benchmark]
fn dfa_1_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa1.is_match(black_box("a"))))
        .sum()
}

#[library_benchmark]
fn onepass_1_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(OnePass1.is_match(black_box("a"))))
        .sum()
}

#[library_benchmark]
fn dfa_3_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa3.is_match(black_box("abc"))))
        .sum()
}

#[library_benchmark]
fn onepass_3_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(OnePass3.is_match(black_box("abc"))))
        .sum()
}

#[library_benchmark]
fn dfa_5_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa5.is_match(black_box("abcde"))))
        .sum()
}

#[library_benchmark]
fn onepass_5_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(OnePass5.is_match(black_box("abcde"))))
        .sum()
}

#[library_benchmark]
fn dfa_6_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa6.is_match(black_box("abcdef"))))
        .sum()
}

#[library_benchmark]
fn onepass_6_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(OnePass6.is_match(black_box("abcdef"))))
        .sum()
}

#[library_benchmark]
fn dfa_7_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa7.is_match(black_box("abcdefg"))))
        .sum()
}

#[library_benchmark]
fn onepass_7_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(OnePass7.is_match(black_box("abcdefg"))))
        .sum()
}

macro_rules! class_is_match_bench {
    ($fn_name:ident, $ty:ident, $haystack:literal) => {
        #[library_benchmark]
        fn $fn_name() -> usize {
            (0..ITERATIONS)
                .map(|_| usize::from($ty.is_match(black_box($haystack))))
                .sum()
        }
    };
}

class_is_match_bench!(dfa_class_1_is_match, DfaClass1, "a");
class_is_match_bench!(onepass_class_1_is_match, OnePassClass1, "a");
class_is_match_bench!(dfa_class_2_is_match, DfaClass2, "ab");
class_is_match_bench!(onepass_class_2_is_match, OnePassClass2, "ab");
class_is_match_bench!(dfa_class_3_is_match, DfaClass3, "abc");
class_is_match_bench!(onepass_class_3_is_match, OnePassClass3, "abc");
class_is_match_bench!(dfa_class_4_is_match, DfaClass4, "abcd");
class_is_match_bench!(onepass_class_4_is_match, OnePassClass4, "abcd");
class_is_match_bench!(dfa_class_5_is_match, DfaClass5, "abcde");
class_is_match_bench!(onepass_class_5_is_match, OnePassClass5, "abcde");
class_is_match_bench!(dfa_class_6_is_match, DfaClass6, "abcdef");
class_is_match_bench!(onepass_class_6_is_match, OnePassClass6, "abcdef");
class_is_match_bench!(dfa_class_7_is_match, DfaClass7, "abcdefg");
class_is_match_bench!(onepass_class_7_is_match, OnePassClass7, "abcdefg");
class_is_match_bench!(dfa_class_8_is_match, DfaClass8, "abcdefgh");
class_is_match_bench!(onepass_class_8_is_match, OnePassClass8, "abcdefgh");
class_is_match_bench!(dfa_class_9_is_match, DfaClass9, "abcdefghi");
class_is_match_bench!(onepass_class_9_is_match, OnePassClass9, "abcdefghi");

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
        dfa_2_is_match,
        dfa_4_is_match,
        dfa_8_is_match,
        dfa_1_is_match,
        onepass_1_is_match,
        dfa_3_is_match,
        onepass_3_is_match,
        dfa_5_is_match,
        onepass_5_is_match,
        dfa_6_is_match,
        onepass_6_is_match,
        dfa_7_is_match,
        onepass_7_is_match,
        dfa_class_1_is_match,
        onepass_class_1_is_match,
        dfa_class_2_is_match,
        onepass_class_2_is_match,
        dfa_class_3_is_match,
        onepass_class_3_is_match,
        dfa_class_4_is_match,
        onepass_class_4_is_match,
        dfa_class_5_is_match,
        onepass_class_5_is_match,
        dfa_class_6_is_match,
        onepass_class_6_is_match,
        dfa_class_7_is_match,
        onepass_class_7_is_match,
        dfa_class_8_is_match,
        onepass_class_8_is_match,
        dfa_class_9_is_match,
        onepass_class_9_is_match,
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
