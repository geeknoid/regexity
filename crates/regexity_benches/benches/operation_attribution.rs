#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    reason = "benchmark harness"
)]

use std::sync::OnceLock;

use std::{hint::black_box, time::Duration};

use criterion::Criterion;
use regexity::{Push, Pushable, Regex, regex};

include!("support/gungraun_config.rs");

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

#[metabench::benchmark(INHERITED_IS_MATCH, "operation_attribution", "onepass_is_match")]
fn inherited_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Inherited.is_match(black_box(HAYSTACK))))
        .sum()
}

#[metabench::benchmark(SELECTED_IS_MATCH, "operation_attribution", "selected_is_match")]
fn selected_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Selected.is_match(black_box(HAYSTACK))))
        .sum()
}

#[metabench::benchmark(
    HELDOUT_2_ONEPASS_IS_MATCH,
    "operation_attribution",
    "heldout_2_onepass_is_match"
)]
fn heldout_2_onepass_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Heldout2OnePass.is_match(black_box("ab"))))
        .sum()
}

#[metabench::benchmark(
    HELDOUT_2_SELECTED_IS_MATCH,
    "operation_attribution",
    "heldout_2_selected_is_match"
)]
fn heldout_2_selected_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Selected2.is_match(black_box("ab"))))
        .sum()
}

#[metabench::benchmark(
    HELDOUT_4_ONEPASS_IS_MATCH,
    "operation_attribution",
    "heldout_4_onepass_is_match"
)]
fn heldout_4_onepass_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Heldout4OnePass.is_match(black_box("abcd"))))
        .sum()
}

#[metabench::benchmark(
    HELDOUT_4_SELECTED_IS_MATCH,
    "operation_attribution",
    "heldout_4_selected_is_match"
)]
fn heldout_4_selected_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Selected4.is_match(black_box("abcd"))))
        .sum()
}

#[metabench::benchmark(DFA_2_IS_MATCH, "operation_attribution", "dfa_2_is_match")]
fn dfa_2_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa2.is_match(black_box("ab"))))
        .sum()
}

#[metabench::benchmark(DFA_4_IS_MATCH, "operation_attribution", "dfa_4_is_match")]
fn dfa_4_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa4.is_match(black_box("abcd"))))
        .sum()
}

#[metabench::benchmark(DFA_8_IS_MATCH, "operation_attribution", "dfa_8_is_match")]
fn dfa_8_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa8.is_match(black_box(HAYSTACK))))
        .sum()
}

#[metabench::benchmark(DFA_1_IS_MATCH, "operation_attribution", "dfa_1_is_match")]
fn dfa_1_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa1.is_match(black_box("a"))))
        .sum()
}

#[metabench::benchmark(ONEPASS_1_IS_MATCH, "operation_attribution", "onepass_1_is_match")]
fn onepass_1_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(OnePass1.is_match(black_box("a"))))
        .sum()
}

#[metabench::benchmark(DFA_3_IS_MATCH, "operation_attribution", "dfa_3_is_match")]
fn dfa_3_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa3.is_match(black_box("abc"))))
        .sum()
}

#[metabench::benchmark(ONEPASS_3_IS_MATCH, "operation_attribution", "onepass_3_is_match")]
fn onepass_3_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(OnePass3.is_match(black_box("abc"))))
        .sum()
}

#[metabench::benchmark(DFA_5_IS_MATCH, "operation_attribution", "dfa_5_is_match")]
fn dfa_5_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa5.is_match(black_box("abcde"))))
        .sum()
}

#[metabench::benchmark(ONEPASS_5_IS_MATCH, "operation_attribution", "onepass_5_is_match")]
fn onepass_5_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(OnePass5.is_match(black_box("abcde"))))
        .sum()
}

#[metabench::benchmark(DFA_6_IS_MATCH, "operation_attribution", "dfa_6_is_match")]
fn dfa_6_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa6.is_match(black_box("abcdef"))))
        .sum()
}

#[metabench::benchmark(ONEPASS_6_IS_MATCH, "operation_attribution", "onepass_6_is_match")]
fn onepass_6_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(OnePass6.is_match(black_box("abcdef"))))
        .sum()
}

#[metabench::benchmark(DFA_7_IS_MATCH, "operation_attribution", "dfa_7_is_match")]
fn dfa_7_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(Dfa7.is_match(black_box("abcdefg"))))
        .sum()
}

#[metabench::benchmark(ONEPASS_7_IS_MATCH, "operation_attribution", "onepass_7_is_match")]
fn onepass_7_is_match() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(OnePass7.is_match(black_box("abcdefg"))))
        .sum()
}

macro_rules! class_is_match_bench {
    ($identity:ident, $label:literal, $fn_name:ident, $ty:ident, $haystack:literal) => {
        #[metabench::benchmark($identity, "operation_attribution", $label)]
        fn $fn_name() -> usize {
            (0..ITERATIONS)
                .map(|_| usize::from($ty.is_match(black_box($haystack))))
                .sum()
        }
    };
}

class_is_match_bench!(
    DFA_CLASS_1_IS_MATCH,
    "dfa_class_1_is_match",
    dfa_class_1_is_match,
    DfaClass1,
    "a"
);
class_is_match_bench!(
    ONEPASS_CLASS_1_IS_MATCH,
    "onepass_class_1_is_match",
    onepass_class_1_is_match,
    OnePassClass1,
    "a"
);
class_is_match_bench!(
    DFA_CLASS_2_IS_MATCH,
    "dfa_class_2_is_match",
    dfa_class_2_is_match,
    DfaClass2,
    "ab"
);
class_is_match_bench!(
    ONEPASS_CLASS_2_IS_MATCH,
    "onepass_class_2_is_match",
    onepass_class_2_is_match,
    OnePassClass2,
    "ab"
);
class_is_match_bench!(
    DFA_CLASS_3_IS_MATCH,
    "dfa_class_3_is_match",
    dfa_class_3_is_match,
    DfaClass3,
    "abc"
);
class_is_match_bench!(
    ONEPASS_CLASS_3_IS_MATCH,
    "onepass_class_3_is_match",
    onepass_class_3_is_match,
    OnePassClass3,
    "abc"
);
class_is_match_bench!(
    DFA_CLASS_4_IS_MATCH,
    "dfa_class_4_is_match",
    dfa_class_4_is_match,
    DfaClass4,
    "abcd"
);
class_is_match_bench!(
    ONEPASS_CLASS_4_IS_MATCH,
    "onepass_class_4_is_match",
    onepass_class_4_is_match,
    OnePassClass4,
    "abcd"
);
class_is_match_bench!(
    DFA_CLASS_5_IS_MATCH,
    "dfa_class_5_is_match",
    dfa_class_5_is_match,
    DfaClass5,
    "abcde"
);
class_is_match_bench!(
    ONEPASS_CLASS_5_IS_MATCH,
    "onepass_class_5_is_match",
    onepass_class_5_is_match,
    OnePassClass5,
    "abcde"
);
class_is_match_bench!(
    DFA_CLASS_6_IS_MATCH,
    "dfa_class_6_is_match",
    dfa_class_6_is_match,
    DfaClass6,
    "abcdef"
);
class_is_match_bench!(
    ONEPASS_CLASS_6_IS_MATCH,
    "onepass_class_6_is_match",
    onepass_class_6_is_match,
    OnePassClass6,
    "abcdef"
);
class_is_match_bench!(
    DFA_CLASS_7_IS_MATCH,
    "dfa_class_7_is_match",
    dfa_class_7_is_match,
    DfaClass7,
    "abcdefg"
);
class_is_match_bench!(
    ONEPASS_CLASS_7_IS_MATCH,
    "onepass_class_7_is_match",
    onepass_class_7_is_match,
    OnePassClass7,
    "abcdefg"
);
class_is_match_bench!(
    DFA_CLASS_8_IS_MATCH,
    "dfa_class_8_is_match",
    dfa_class_8_is_match,
    DfaClass8,
    "abcdefgh"
);
class_is_match_bench!(
    ONEPASS_CLASS_8_IS_MATCH,
    "onepass_class_8_is_match",
    onepass_class_8_is_match,
    OnePassClass8,
    "abcdefgh"
);
class_is_match_bench!(
    DFA_CLASS_9_IS_MATCH,
    "dfa_class_9_is_match",
    dfa_class_9_is_match,
    DfaClass9,
    "abcdefghi"
);
class_is_match_bench!(
    ONEPASS_CLASS_9_IS_MATCH,
    "onepass_class_9_is_match",
    onepass_class_9_is_match,
    OnePassClass9,
    "abcdefghi"
);

#[metabench::benchmark(INHERITED_FIND, "operation_attribution", "onepass_find")]
fn inherited_find() -> usize {
    (0..ITERATIONS)
        .map(|_| Inherited.find(black_box(HAYSTACK)).map_or(0, |m| m.end()))
        .sum()
}

#[metabench::benchmark(SELECTED_FIND, "operation_attribution", "selected_find")]
fn selected_find() -> usize {
    (0..ITERATIONS)
        .map(|_| Selected.find(black_box(HAYSTACK)).map_or(0, |m| m.end()))
        .sum()
}

#[metabench::benchmark(INHERITED_CAPTURES, "operation_attribution", "onepass_captures")]
fn inherited_captures() -> usize {
    (0..ITERATIONS)
        .map(|_| {
            Inherited
                .captures(black_box(HAYSTACK))
                .map_or(0, |captures| captures.get(1).map_or(0, |m| m.len()))
        })
        .sum()
}

#[metabench::benchmark(SELECTED_CAPTURES, "operation_attribution", "selected_captures")]
fn selected_captures() -> usize {
    (0..ITERATIONS)
        .map(|_| {
            Selected
                .captures(black_box(HAYSTACK))
                .map_or(0, |captures| captures.get(1).map_or(0, |m| m.len()))
        })
        .sum()
}

#[metabench::benchmark(
    SINGLE_ELIGIBLE_ANCHORED_IS_MATCH_AT,
    "operation_attribution",
    "single_eligible_anchored_is_match_at"
)]
fn single_eligible_anchored_is_match_at() -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(SingleAnchored.is_match_at(black_box(HAYSTACK), 0)))
        .sum()
}

#[metabench::benchmark(DELEGATED_PUSH_FIND, "operation_attribution", "delegated_push_find")]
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
    ($identity:ident, $label:literal, $name:ident, $matcher:ident, $haystack:expr, $replacement:expr) => {
        #[metabench::benchmark($identity, "operation_attribution", $label)]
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
    ($identity:ident, $label:literal, $name:ident, $matcher:ident, $haystack:expr) => {
        #[metabench::benchmark($identity, "operation_attribution", $label)]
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
    ($identity:ident, $label:literal, $name:ident, $matcher:ident, $haystack:expr, $limit:expr) => {
        #[metabench::benchmark($identity, "operation_attribution", $label)]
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
    INHERITED_REPLACE_SPARSE_SHORT,
    "onepass_replace_sparse_short",
    inherited_replace_sparse_short,
    InheritedOutput,
    SPARSE_SHORT,
    "xy"
);
replacement_case!(
    SELECTED_REPLACE_SPARSE_SHORT,
    "selected_replace_sparse_short",
    selected_replace_sparse_short,
    SelectedOutput,
    SPARSE_SHORT,
    "xy"
);
replacement_case!(
    INHERITED_REPLACE_DENSE_LONG,
    "onepass_replace_dense_long",
    inherited_replace_dense_long,
    InheritedOutput,
    DENSE_LONG,
    "xy"
);
replacement_case!(
    SELECTED_REPLACE_DENSE_LONG,
    "selected_replace_dense_long",
    selected_replace_dense_long,
    SelectedOutput,
    DENSE_LONG,
    "xy"
);
replacement_case!(
    INHERITED_REPLACE_CAPTURES_SPARSE_LONG,
    "onepass_replace_captures_sparse_long",
    inherited_replace_captures_sparse_long,
    InheritedOutput,
    SPARSE_LONG,
    "$1$1"
);
replacement_case!(
    SELECTED_REPLACE_CAPTURES_SPARSE_LONG,
    "selected_replace_captures_sparse_long",
    selected_replace_captures_sparse_long,
    SelectedOutput,
    SPARSE_LONG,
    "$1$1"
);
replacement_case!(
    INHERITED_REPLACE_CAPTURES_DENSE_SHORT,
    "onepass_replace_captures_dense_short",
    inherited_replace_captures_dense_short,
    InheritedOutput,
    DENSE_SHORT,
    "$1$1"
);
replacement_case!(
    SELECTED_REPLACE_CAPTURES_DENSE_SHORT,
    "selected_replace_captures_dense_short",
    selected_replace_captures_dense_short,
    SelectedOutput,
    DENSE_SHORT,
    "$1$1"
);
replacement_case!(
    INHERITED_REPLACE_EMPTY,
    "onepass_replace_empty",
    inherited_replace_empty,
    InheritedEmpty,
    SPARSE_SHORT,
    "-"
);
replacement_case!(
    SELECTED_REPLACE_EMPTY,
    "selected_replace_empty",
    selected_replace_empty,
    SelectedEmpty,
    SPARSE_SHORT,
    "-"
);

split_case!(
    INHERITED_SPLIT_SPARSE_LONG,
    "onepass_split_sparse_long",
    inherited_split_sparse_long,
    InheritedOutput,
    SPARSE_LONG
);
split_case!(
    SELECTED_SPLIT_SPARSE_LONG,
    "selected_split_sparse_long",
    selected_split_sparse_long,
    SelectedOutput,
    SPARSE_LONG
);
split_case!(
    INHERITED_SPLIT_DENSE_SHORT,
    "onepass_split_dense_short",
    inherited_split_dense_short,
    InheritedOutput,
    DENSE_SHORT
);
split_case!(
    SELECTED_SPLIT_DENSE_SHORT,
    "selected_split_dense_short",
    selected_split_dense_short,
    SelectedOutput,
    DENSE_SHORT
);
split_case!(
    INHERITED_SPLIT_EMPTY,
    "onepass_split_empty",
    inherited_split_empty,
    InheritedEmpty,
    SPARSE_SHORT
);
split_case!(
    SELECTED_SPLIT_EMPTY,
    "selected_split_empty",
    selected_split_empty,
    SelectedEmpty,
    SPARSE_SHORT
);
splitn_case!(
    INHERITED_SPLITN_DENSE_LONG_LIMIT_2,
    "onepass_splitn_dense_long_limit_2",
    inherited_splitn_dense_long_limit_2,
    InheritedOutput,
    DENSE_LONG,
    2
);
splitn_case!(
    SELECTED_SPLITN_DENSE_LONG_LIMIT_2,
    "selected_splitn_dense_long_limit_2",
    selected_splitn_dense_long_limit_2,
    SelectedOutput,
    DENSE_LONG,
    2
);
splitn_case!(
    INHERITED_SPLITN_DENSE_LONG_LIMIT_32,
    "onepass_splitn_dense_long_limit_32",
    inherited_splitn_dense_long_limit_32,
    InheritedOutput,
    DENSE_LONG,
    32
);
splitn_case!(
    SELECTED_SPLITN_DENSE_LONG_LIMIT_32,
    "selected_splitn_dense_long_limit_32",
    selected_splitn_dense_long_limit_32,
    SelectedOutput,
    DENSE_LONG,
    32
);

fn setup_inherited_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)(e)(f)(g)(h)").expect("competitive operation compiles")
    });
    assert_eq!(
        inherited_is_match_competitive(reference),
        inherited_is_match(),
        "onepass_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(INHERITED_IS_MATCH_COMPETITIVE, "operation_attribution", "onepass_is_match_competitive", gungraun_setup = setup_inherited_is_match_competitive)]
fn inherited_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box(HAYSTACK))))
        .sum()
}

fn setup_selected_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)(e)(f)(g)(h)").expect("competitive operation compiles")
    });
    assert_eq!(
        selected_is_match_competitive(reference),
        selected_is_match(),
        "selected_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(SELECTED_IS_MATCH_COMPETITIVE, "operation_attribution", "selected_is_match_competitive", gungraun_setup = setup_selected_is_match_competitive)]
fn selected_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box(HAYSTACK))))
        .sum()
}

fn setup_heldout_2_onepass_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("\\A(a)(b)").expect("competitive operation compiles"));
    assert_eq!(
        heldout_2_onepass_is_match_competitive(reference),
        heldout_2_onepass_is_match(),
        "heldout_2_onepass_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(HELDOUT_2_ONEPASS_IS_MATCH_COMPETITIVE, "operation_attribution", "heldout_2_onepass_is_match_competitive", gungraun_setup = setup_heldout_2_onepass_is_match_competitive)]
fn heldout_2_onepass_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("ab"))))
        .sum()
}

fn setup_heldout_2_selected_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("\\A(a)(b)").expect("competitive operation compiles"));
    assert_eq!(
        heldout_2_selected_is_match_competitive(reference),
        heldout_2_selected_is_match(),
        "heldout_2_selected_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(HELDOUT_2_SELECTED_IS_MATCH_COMPETITIVE, "operation_attribution", "heldout_2_selected_is_match_competitive", gungraun_setup = setup_heldout_2_selected_is_match_competitive)]
fn heldout_2_selected_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("ab"))))
        .sum()
}

fn setup_heldout_4_onepass_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)").expect("competitive operation compiles")
    });
    assert_eq!(
        heldout_4_onepass_is_match_competitive(reference),
        heldout_4_onepass_is_match(),
        "heldout_4_onepass_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(HELDOUT_4_ONEPASS_IS_MATCH_COMPETITIVE, "operation_attribution", "heldout_4_onepass_is_match_competitive", gungraun_setup = setup_heldout_4_onepass_is_match_competitive)]
fn heldout_4_onepass_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcd"))))
        .sum()
}

fn setup_heldout_4_selected_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)").expect("competitive operation compiles")
    });
    assert_eq!(
        heldout_4_selected_is_match_competitive(reference),
        heldout_4_selected_is_match(),
        "heldout_4_selected_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(HELDOUT_4_SELECTED_IS_MATCH_COMPETITIVE, "operation_attribution", "heldout_4_selected_is_match_competitive", gungraun_setup = setup_heldout_4_selected_is_match_competitive)]
fn heldout_4_selected_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcd"))))
        .sum()
}

fn setup_dfa_2_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("\\A(a)(b)").expect("competitive operation compiles"));
    assert_eq!(
        dfa_2_is_match_competitive(reference),
        dfa_2_is_match(),
        "dfa_2_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_2_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_2_is_match_competitive", gungraun_setup = setup_dfa_2_is_match_competitive)]
fn dfa_2_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("ab"))))
        .sum()
}

fn setup_dfa_4_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)").expect("competitive operation compiles")
    });
    assert_eq!(
        dfa_4_is_match_competitive(reference),
        dfa_4_is_match(),
        "dfa_4_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_4_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_4_is_match_competitive", gungraun_setup = setup_dfa_4_is_match_competitive)]
fn dfa_4_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcd"))))
        .sum()
}

fn setup_dfa_8_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)(e)(f)(g)(h)").expect("competitive operation compiles")
    });
    assert_eq!(
        dfa_8_is_match_competitive(reference),
        dfa_8_is_match(),
        "dfa_8_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_8_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_8_is_match_competitive", gungraun_setup = setup_dfa_8_is_match_competitive)]
fn dfa_8_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box(HAYSTACK))))
        .sum()
}

fn setup_dfa_1_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("\\A(a)").expect("competitive operation compiles"));
    assert_eq!(
        dfa_1_is_match_competitive(reference),
        dfa_1_is_match(),
        "dfa_1_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_1_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_1_is_match_competitive", gungraun_setup = setup_dfa_1_is_match_competitive)]
fn dfa_1_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("a"))))
        .sum()
}

fn setup_onepass_1_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("\\A(a)").expect("competitive operation compiles"));
    assert_eq!(
        onepass_1_is_match_competitive(reference),
        onepass_1_is_match(),
        "onepass_1_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(ONEPASS_1_IS_MATCH_COMPETITIVE, "operation_attribution", "onepass_1_is_match_competitive", gungraun_setup = setup_onepass_1_is_match_competitive)]
fn onepass_1_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("a"))))
        .sum()
}

fn setup_dfa_3_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("\\A(a)(b)(c)").expect("competitive operation compiles"));
    assert_eq!(
        dfa_3_is_match_competitive(reference),
        dfa_3_is_match(),
        "dfa_3_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_3_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_3_is_match_competitive", gungraun_setup = setup_dfa_3_is_match_competitive)]
fn dfa_3_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abc"))))
        .sum()
}

fn setup_onepass_3_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("\\A(a)(b)(c)").expect("competitive operation compiles"));
    assert_eq!(
        onepass_3_is_match_competitive(reference),
        onepass_3_is_match(),
        "onepass_3_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(ONEPASS_3_IS_MATCH_COMPETITIVE, "operation_attribution", "onepass_3_is_match_competitive", gungraun_setup = setup_onepass_3_is_match_competitive)]
fn onepass_3_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abc"))))
        .sum()
}

fn setup_dfa_5_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)(e)").expect("competitive operation compiles")
    });
    assert_eq!(
        dfa_5_is_match_competitive(reference),
        dfa_5_is_match(),
        "dfa_5_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_5_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_5_is_match_competitive", gungraun_setup = setup_dfa_5_is_match_competitive)]
fn dfa_5_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcde"))))
        .sum()
}

fn setup_onepass_5_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)(e)").expect("competitive operation compiles")
    });
    assert_eq!(
        onepass_5_is_match_competitive(reference),
        onepass_5_is_match(),
        "onepass_5_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(ONEPASS_5_IS_MATCH_COMPETITIVE, "operation_attribution", "onepass_5_is_match_competitive", gungraun_setup = setup_onepass_5_is_match_competitive)]
fn onepass_5_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcde"))))
        .sum()
}

fn setup_dfa_6_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)(e)(f)").expect("competitive operation compiles")
    });
    assert_eq!(
        dfa_6_is_match_competitive(reference),
        dfa_6_is_match(),
        "dfa_6_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_6_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_6_is_match_competitive", gungraun_setup = setup_dfa_6_is_match_competitive)]
fn dfa_6_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcdef"))))
        .sum()
}

fn setup_onepass_6_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)(e)(f)").expect("competitive operation compiles")
    });
    assert_eq!(
        onepass_6_is_match_competitive(reference),
        onepass_6_is_match(),
        "onepass_6_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(ONEPASS_6_IS_MATCH_COMPETITIVE, "operation_attribution", "onepass_6_is_match_competitive", gungraun_setup = setup_onepass_6_is_match_competitive)]
fn onepass_6_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcdef"))))
        .sum()
}

fn setup_dfa_7_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)(e)(f)(g)").expect("competitive operation compiles")
    });
    assert_eq!(
        dfa_7_is_match_competitive(reference),
        dfa_7_is_match(),
        "dfa_7_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_7_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_7_is_match_competitive", gungraun_setup = setup_dfa_7_is_match_competitive)]
fn dfa_7_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcdefg"))))
        .sum()
}

fn setup_onepass_7_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)(e)(f)(g)").expect("competitive operation compiles")
    });
    assert_eq!(
        onepass_7_is_match_competitive(reference),
        onepass_7_is_match(),
        "onepass_7_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(ONEPASS_7_IS_MATCH_COMPETITIVE, "operation_attribution", "onepass_7_is_match_competitive", gungraun_setup = setup_onepass_7_is_match_competitive)]
fn onepass_7_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcdefg"))))
        .sum()
}

fn setup_dfa_class_1_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("\\A([a-z])").expect("competitive operation compiles"));
    assert_eq!(
        dfa_class_1_is_match_competitive(reference),
        dfa_class_1_is_match(),
        "dfa_class_1_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_CLASS_1_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_class_1_is_match_competitive", gungraun_setup = setup_dfa_class_1_is_match_competitive)]
fn dfa_class_1_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("a"))))
        .sum()
}

fn setup_onepass_class_1_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("\\A([a-z])").expect("competitive operation compiles"));
    assert_eq!(
        onepass_class_1_is_match_competitive(reference),
        onepass_class_1_is_match(),
        "onepass_class_1_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(ONEPASS_CLASS_1_IS_MATCH_COMPETITIVE, "operation_attribution", "onepass_class_1_is_match_competitive", gungraun_setup = setup_onepass_class_1_is_match_competitive)]
fn onepass_class_1_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("a"))))
        .sum()
}

fn setup_dfa_class_2_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])").expect("competitive operation compiles")
    });
    assert_eq!(
        dfa_class_2_is_match_competitive(reference),
        dfa_class_2_is_match(),
        "dfa_class_2_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_CLASS_2_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_class_2_is_match_competitive", gungraun_setup = setup_dfa_class_2_is_match_competitive)]
fn dfa_class_2_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("ab"))))
        .sum()
}

fn setup_onepass_class_2_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])").expect("competitive operation compiles")
    });
    assert_eq!(
        onepass_class_2_is_match_competitive(reference),
        onepass_class_2_is_match(),
        "onepass_class_2_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(ONEPASS_CLASS_2_IS_MATCH_COMPETITIVE, "operation_attribution", "onepass_class_2_is_match_competitive", gungraun_setup = setup_onepass_class_2_is_match_competitive)]
fn onepass_class_2_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("ab"))))
        .sum()
}

fn setup_dfa_class_3_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])([a-z])").expect("competitive operation compiles")
    });
    assert_eq!(
        dfa_class_3_is_match_competitive(reference),
        dfa_class_3_is_match(),
        "dfa_class_3_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_CLASS_3_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_class_3_is_match_competitive", gungraun_setup = setup_dfa_class_3_is_match_competitive)]
fn dfa_class_3_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abc"))))
        .sum()
}

fn setup_onepass_class_3_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])([a-z])").expect("competitive operation compiles")
    });
    assert_eq!(
        onepass_class_3_is_match_competitive(reference),
        onepass_class_3_is_match(),
        "onepass_class_3_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(ONEPASS_CLASS_3_IS_MATCH_COMPETITIVE, "operation_attribution", "onepass_class_3_is_match_competitive", gungraun_setup = setup_onepass_class_3_is_match_competitive)]
fn onepass_class_3_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abc"))))
        .sum()
}

fn setup_dfa_class_4_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])([a-z])([a-z])")
            .expect("competitive operation compiles")
    });
    assert_eq!(
        dfa_class_4_is_match_competitive(reference),
        dfa_class_4_is_match(),
        "dfa_class_4_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_CLASS_4_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_class_4_is_match_competitive", gungraun_setup = setup_dfa_class_4_is_match_competitive)]
fn dfa_class_4_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcd"))))
        .sum()
}

fn setup_onepass_class_4_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])([a-z])([a-z])")
            .expect("competitive operation compiles")
    });
    assert_eq!(
        onepass_class_4_is_match_competitive(reference),
        onepass_class_4_is_match(),
        "onepass_class_4_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(ONEPASS_CLASS_4_IS_MATCH_COMPETITIVE, "operation_attribution", "onepass_class_4_is_match_competitive", gungraun_setup = setup_onepass_class_4_is_match_competitive)]
fn onepass_class_4_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcd"))))
        .sum()
}

fn setup_dfa_class_5_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])([a-z])([a-z])([a-z])")
            .expect("competitive operation compiles")
    });
    assert_eq!(
        dfa_class_5_is_match_competitive(reference),
        dfa_class_5_is_match(),
        "dfa_class_5_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_CLASS_5_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_class_5_is_match_competitive", gungraun_setup = setup_dfa_class_5_is_match_competitive)]
fn dfa_class_5_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcde"))))
        .sum()
}

fn setup_onepass_class_5_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])([a-z])([a-z])([a-z])")
            .expect("competitive operation compiles")
    });
    assert_eq!(
        onepass_class_5_is_match_competitive(reference),
        onepass_class_5_is_match(),
        "onepass_class_5_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(ONEPASS_CLASS_5_IS_MATCH_COMPETITIVE, "operation_attribution", "onepass_class_5_is_match_competitive", gungraun_setup = setup_onepass_class_5_is_match_competitive)]
fn onepass_class_5_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcde"))))
        .sum()
}

fn setup_dfa_class_6_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])")
            .expect("competitive operation compiles")
    });
    assert_eq!(
        dfa_class_6_is_match_competitive(reference),
        dfa_class_6_is_match(),
        "dfa_class_6_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_CLASS_6_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_class_6_is_match_competitive", gungraun_setup = setup_dfa_class_6_is_match_competitive)]
fn dfa_class_6_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcdef"))))
        .sum()
}

fn setup_onepass_class_6_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])")
            .expect("competitive operation compiles")
    });
    assert_eq!(
        onepass_class_6_is_match_competitive(reference),
        onepass_class_6_is_match(),
        "onepass_class_6_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(ONEPASS_CLASS_6_IS_MATCH_COMPETITIVE, "operation_attribution", "onepass_class_6_is_match_competitive", gungraun_setup = setup_onepass_class_6_is_match_competitive)]
fn onepass_class_6_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcdef"))))
        .sum()
}

fn setup_dfa_class_7_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])")
            .expect("competitive operation compiles")
    });
    assert_eq!(
        dfa_class_7_is_match_competitive(reference),
        dfa_class_7_is_match(),
        "dfa_class_7_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_CLASS_7_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_class_7_is_match_competitive", gungraun_setup = setup_dfa_class_7_is_match_competitive)]
fn dfa_class_7_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcdefg"))))
        .sum()
}

fn setup_onepass_class_7_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])")
            .expect("competitive operation compiles")
    });
    assert_eq!(
        onepass_class_7_is_match_competitive(reference),
        onepass_class_7_is_match(),
        "onepass_class_7_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(ONEPASS_CLASS_7_IS_MATCH_COMPETITIVE, "operation_attribution", "onepass_class_7_is_match_competitive", gungraun_setup = setup_onepass_class_7_is_match_competitive)]
fn onepass_class_7_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcdefg"))))
        .sum()
}

fn setup_dfa_class_8_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])")
            .expect("competitive operation compiles")
    });
    assert_eq!(
        dfa_class_8_is_match_competitive(reference),
        dfa_class_8_is_match(),
        "dfa_class_8_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_CLASS_8_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_class_8_is_match_competitive", gungraun_setup = setup_dfa_class_8_is_match_competitive)]
fn dfa_class_8_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcdefgh"))))
        .sum()
}

fn setup_onepass_class_8_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])")
            .expect("competitive operation compiles")
    });
    assert_eq!(
        onepass_class_8_is_match_competitive(reference),
        onepass_class_8_is_match(),
        "onepass_class_8_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(ONEPASS_CLASS_8_IS_MATCH_COMPETITIVE, "operation_attribution", "onepass_class_8_is_match_competitive", gungraun_setup = setup_onepass_class_8_is_match_competitive)]
fn onepass_class_8_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcdefgh"))))
        .sum()
}

fn setup_dfa_class_9_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])")
            .expect("competitive operation compiles")
    });
    assert_eq!(
        dfa_class_9_is_match_competitive(reference),
        dfa_class_9_is_match(),
        "dfa_class_9_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DFA_CLASS_9_IS_MATCH_COMPETITIVE, "operation_attribution", "dfa_class_9_is_match_competitive", gungraun_setup = setup_dfa_class_9_is_match_competitive)]
fn dfa_class_9_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcdefghi"))))
        .sum()
}

fn setup_onepass_class_9_is_match_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])([a-z])")
            .expect("competitive operation compiles")
    });
    assert_eq!(
        onepass_class_9_is_match_competitive(reference),
        onepass_class_9_is_match(),
        "onepass_class_9_is_match_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(ONEPASS_CLASS_9_IS_MATCH_COMPETITIVE, "operation_attribution", "onepass_class_9_is_match_competitive", gungraun_setup = setup_onepass_class_9_is_match_competitive)]
fn onepass_class_9_is_match_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match(black_box("abcdefghi"))))
        .sum()
}

fn setup_inherited_find_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)(e)(f)(g)(h)").expect("competitive operation compiles")
    });
    assert_eq!(
        inherited_find_competitive(reference),
        inherited_find(),
        "onepass_find_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(INHERITED_FIND_COMPETITIVE, "operation_attribution", "onepass_find_competitive", gungraun_setup = setup_inherited_find_competitive)]
fn inherited_find_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| reference.find(black_box(HAYSTACK)).map_or(0, |m| m.end()))
        .sum()
}

fn setup_selected_find_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)(e)(f)(g)(h)").expect("competitive operation compiles")
    });
    assert_eq!(
        selected_find_competitive(reference),
        selected_find(),
        "selected_find_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(SELECTED_FIND_COMPETITIVE, "operation_attribution", "selected_find_competitive", gungraun_setup = setup_selected_find_competitive)]
fn selected_find_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| reference.find(black_box(HAYSTACK)).map_or(0, |m| m.end()))
        .sum()
}

fn setup_inherited_captures_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)(e)(f)(g)(h)").expect("competitive operation compiles")
    });
    assert_eq!(
        inherited_captures_competitive(reference),
        inherited_captures(),
        "onepass_captures_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(INHERITED_CAPTURES_COMPETITIVE, "operation_attribution", "onepass_captures_competitive", gungraun_setup = setup_inherited_captures_competitive)]
fn inherited_captures_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| {
            reference
                .captures(black_box(HAYSTACK))
                .map_or(0, |captures| captures.get(1).map_or(0, |m| m.len()))
        })
        .sum()
}

fn setup_selected_captures_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new("\\A(a)(b)(c)(d)(e)(f)(g)(h)").expect("competitive operation compiles")
    });
    assert_eq!(
        selected_captures_competitive(reference),
        selected_captures(),
        "selected_captures_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(SELECTED_CAPTURES_COMPETITIVE, "operation_attribution", "selected_captures_competitive", gungraun_setup = setup_selected_captures_competitive)]
fn selected_captures_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| {
            reference
                .captures(black_box(HAYSTACK))
                .map_or(0, |captures| captures.get(1).map_or(0, |m| m.len()))
        })
        .sum()
}

fn setup_single_eligible_anchored_is_match_at_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("\\A(?:ab|a)b").expect("competitive operation compiles"));
    assert_eq!(
        single_eligible_anchored_is_match_at_competitive(reference),
        single_eligible_anchored_is_match_at(),
        "single_eligible_anchored_is_match_at_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(SINGLE_ELIGIBLE_ANCHORED_IS_MATCH_AT_COMPETITIVE, "operation_attribution", "single_eligible_anchored_is_match_at_competitive", gungraun_setup = setup_single_eligible_anchored_is_match_at_competitive)]
fn single_eligible_anchored_is_match_at_competitive(reference: &'static regex::Regex) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from(reference.is_match_at(black_box(HAYSTACK), 0)))
        .sum()
}

fn setup_delegated_push_find_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        delegated_push_find_competitive(reference),
        delegated_push_find(),
        "delegated_push_find_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(DELEGATED_PUSH_FIND_COMPETITIVE, "operation_attribution", "delegated_push_find_competitive", gungraun_setup = setup_delegated_push_find_competitive)]
fn delegated_push_find_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .find_iter(black_box("xxxxabxxxxxxxxabxxxx"))
                .count()
        })
        .sum()
}

fn setup_inherited_replace_sparse_short_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        inherited_replace_sparse_short_competitive(reference),
        inherited_replace_sparse_short(),
        "onepass_replace_sparse_short_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(INHERITED_REPLACE_SPARSE_SHORT_COMPETITIVE, "operation_attribution", "onepass_replace_sparse_short_competitive", gungraun_setup = setup_inherited_replace_sparse_short_competitive)]
fn inherited_replace_sparse_short_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .replace_all(black_box(SPARSE_SHORT), black_box("xy"))
                .len()
        })
        .sum()
}

fn setup_selected_replace_sparse_short_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        selected_replace_sparse_short_competitive(reference),
        selected_replace_sparse_short(),
        "selected_replace_sparse_short_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(SELECTED_REPLACE_SPARSE_SHORT_COMPETITIVE, "operation_attribution", "selected_replace_sparse_short_competitive", gungraun_setup = setup_selected_replace_sparse_short_competitive)]
fn selected_replace_sparse_short_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .replace_all(black_box(SPARSE_SHORT), black_box("xy"))
                .len()
        })
        .sum()
}

fn setup_inherited_replace_dense_long_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        inherited_replace_dense_long_competitive(reference),
        inherited_replace_dense_long(),
        "onepass_replace_dense_long_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(INHERITED_REPLACE_DENSE_LONG_COMPETITIVE, "operation_attribution", "onepass_replace_dense_long_competitive", gungraun_setup = setup_inherited_replace_dense_long_competitive)]
fn inherited_replace_dense_long_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .replace_all(black_box(DENSE_LONG), black_box("xy"))
                .len()
        })
        .sum()
}

fn setup_selected_replace_dense_long_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        selected_replace_dense_long_competitive(reference),
        selected_replace_dense_long(),
        "selected_replace_dense_long_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(SELECTED_REPLACE_DENSE_LONG_COMPETITIVE, "operation_attribution", "selected_replace_dense_long_competitive", gungraun_setup = setup_selected_replace_dense_long_competitive)]
fn selected_replace_dense_long_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .replace_all(black_box(DENSE_LONG), black_box("xy"))
                .len()
        })
        .sum()
}

fn setup_inherited_replace_captures_sparse_long_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        inherited_replace_captures_sparse_long_competitive(reference),
        inherited_replace_captures_sparse_long(),
        "onepass_replace_captures_sparse_long_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(INHERITED_REPLACE_CAPTURES_SPARSE_LONG_COMPETITIVE, "operation_attribution", "onepass_replace_captures_sparse_long_competitive", gungraun_setup = setup_inherited_replace_captures_sparse_long_competitive)]
fn inherited_replace_captures_sparse_long_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .replace_all(black_box(SPARSE_LONG), black_box("$1$1"))
                .len()
        })
        .sum()
}

fn setup_selected_replace_captures_sparse_long_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        selected_replace_captures_sparse_long_competitive(reference),
        selected_replace_captures_sparse_long(),
        "selected_replace_captures_sparse_long_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(SELECTED_REPLACE_CAPTURES_SPARSE_LONG_COMPETITIVE, "operation_attribution", "selected_replace_captures_sparse_long_competitive", gungraun_setup = setup_selected_replace_captures_sparse_long_competitive)]
fn selected_replace_captures_sparse_long_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .replace_all(black_box(SPARSE_LONG), black_box("$1$1"))
                .len()
        })
        .sum()
}

fn setup_inherited_replace_captures_dense_short_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        inherited_replace_captures_dense_short_competitive(reference),
        inherited_replace_captures_dense_short(),
        "onepass_replace_captures_dense_short_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(INHERITED_REPLACE_CAPTURES_DENSE_SHORT_COMPETITIVE, "operation_attribution", "onepass_replace_captures_dense_short_competitive", gungraun_setup = setup_inherited_replace_captures_dense_short_competitive)]
fn inherited_replace_captures_dense_short_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .replace_all(black_box(DENSE_SHORT), black_box("$1$1"))
                .len()
        })
        .sum()
}

fn setup_selected_replace_captures_dense_short_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        selected_replace_captures_dense_short_competitive(reference),
        selected_replace_captures_dense_short(),
        "selected_replace_captures_dense_short_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(SELECTED_REPLACE_CAPTURES_DENSE_SHORT_COMPETITIVE, "operation_attribution", "selected_replace_captures_dense_short_competitive", gungraun_setup = setup_selected_replace_captures_dense_short_competitive)]
fn selected_replace_captures_dense_short_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .replace_all(black_box(DENSE_SHORT), black_box("$1$1"))
                .len()
        })
        .sum()
}

fn setup_inherited_replace_empty_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference =
        REFERENCE.get_or_init(|| regex::Regex::new("()").expect("competitive operation compiles"));
    assert_eq!(
        inherited_replace_empty_competitive(reference),
        inherited_replace_empty(),
        "onepass_replace_empty_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(INHERITED_REPLACE_EMPTY_COMPETITIVE, "operation_attribution", "onepass_replace_empty_competitive", gungraun_setup = setup_inherited_replace_empty_competitive)]
fn inherited_replace_empty_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .replace_all(black_box(SPARSE_SHORT), black_box("-"))
                .len()
        })
        .sum()
}

fn setup_selected_replace_empty_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference =
        REFERENCE.get_or_init(|| regex::Regex::new("()").expect("competitive operation compiles"));
    assert_eq!(
        selected_replace_empty_competitive(reference),
        selected_replace_empty(),
        "selected_replace_empty_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(SELECTED_REPLACE_EMPTY_COMPETITIVE, "operation_attribution", "selected_replace_empty_competitive", gungraun_setup = setup_selected_replace_empty_competitive)]
fn selected_replace_empty_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .replace_all(black_box(SPARSE_SHORT), black_box("-"))
                .len()
        })
        .sum()
}

fn setup_inherited_split_sparse_long_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        inherited_split_sparse_long_competitive(reference),
        inherited_split_sparse_long(),
        "onepass_split_sparse_long_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(INHERITED_SPLIT_SPARSE_LONG_COMPETITIVE, "operation_attribution", "onepass_split_sparse_long_competitive", gungraun_setup = setup_inherited_split_sparse_long_competitive)]
fn inherited_split_sparse_long_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .split(black_box(SPARSE_LONG))
                .map(str::len)
                .sum::<usize>()
        })
        .sum()
}

fn setup_selected_split_sparse_long_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        selected_split_sparse_long_competitive(reference),
        selected_split_sparse_long(),
        "selected_split_sparse_long_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(SELECTED_SPLIT_SPARSE_LONG_COMPETITIVE, "operation_attribution", "selected_split_sparse_long_competitive", gungraun_setup = setup_selected_split_sparse_long_competitive)]
fn selected_split_sparse_long_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .split(black_box(SPARSE_LONG))
                .map(str::len)
                .sum::<usize>()
        })
        .sum()
}

fn setup_inherited_split_dense_short_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        inherited_split_dense_short_competitive(reference),
        inherited_split_dense_short(),
        "onepass_split_dense_short_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(INHERITED_SPLIT_DENSE_SHORT_COMPETITIVE, "operation_attribution", "onepass_split_dense_short_competitive", gungraun_setup = setup_inherited_split_dense_short_competitive)]
fn inherited_split_dense_short_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .split(black_box(DENSE_SHORT))
                .map(str::len)
                .sum::<usize>()
        })
        .sum()
}

fn setup_selected_split_dense_short_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        selected_split_dense_short_competitive(reference),
        selected_split_dense_short(),
        "selected_split_dense_short_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(SELECTED_SPLIT_DENSE_SHORT_COMPETITIVE, "operation_attribution", "selected_split_dense_short_competitive", gungraun_setup = setup_selected_split_dense_short_competitive)]
fn selected_split_dense_short_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .split(black_box(DENSE_SHORT))
                .map(str::len)
                .sum::<usize>()
        })
        .sum()
}

fn setup_inherited_split_empty_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference =
        REFERENCE.get_or_init(|| regex::Regex::new("()").expect("competitive operation compiles"));
    assert_eq!(
        inherited_split_empty_competitive(reference),
        inherited_split_empty(),
        "onepass_split_empty_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(INHERITED_SPLIT_EMPTY_COMPETITIVE, "operation_attribution", "onepass_split_empty_competitive", gungraun_setup = setup_inherited_split_empty_competitive)]
fn inherited_split_empty_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .split(black_box(SPARSE_SHORT))
                .map(str::len)
                .sum::<usize>()
        })
        .sum()
}

fn setup_selected_split_empty_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference =
        REFERENCE.get_or_init(|| regex::Regex::new("()").expect("competitive operation compiles"));
    assert_eq!(
        selected_split_empty_competitive(reference),
        selected_split_empty(),
        "selected_split_empty_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(SELECTED_SPLIT_EMPTY_COMPETITIVE, "operation_attribution", "selected_split_empty_competitive", gungraun_setup = setup_selected_split_empty_competitive)]
fn selected_split_empty_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .split(black_box(SPARSE_SHORT))
                .map(str::len)
                .sum::<usize>()
        })
        .sum()
}

fn setup_inherited_splitn_dense_long_limit_2_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        inherited_splitn_dense_long_limit_2_competitive(reference),
        inherited_splitn_dense_long_limit_2(),
        "onepass_splitn_dense_long_limit_2_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(INHERITED_SPLITN_DENSE_LONG_LIMIT_2_COMPETITIVE, "operation_attribution", "onepass_splitn_dense_long_limit_2_competitive", gungraun_setup = setup_inherited_splitn_dense_long_limit_2_competitive)]
fn inherited_splitn_dense_long_limit_2_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .splitn(black_box(DENSE_LONG), black_box(2))
                .map(str::len)
                .sum::<usize>()
        })
        .sum()
}

fn setup_selected_splitn_dense_long_limit_2_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        selected_splitn_dense_long_limit_2_competitive(reference),
        selected_splitn_dense_long_limit_2(),
        "selected_splitn_dense_long_limit_2_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(SELECTED_SPLITN_DENSE_LONG_LIMIT_2_COMPETITIVE, "operation_attribution", "selected_splitn_dense_long_limit_2_competitive", gungraun_setup = setup_selected_splitn_dense_long_limit_2_competitive)]
fn selected_splitn_dense_long_limit_2_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .splitn(black_box(DENSE_LONG), black_box(2))
                .map(str::len)
                .sum::<usize>()
        })
        .sum()
}

fn setup_inherited_splitn_dense_long_limit_32_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        inherited_splitn_dense_long_limit_32_competitive(reference),
        inherited_splitn_dense_long_limit_32(),
        "onepass_splitn_dense_long_limit_32_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(INHERITED_SPLITN_DENSE_LONG_LIMIT_32_COMPETITIVE, "operation_attribution", "onepass_splitn_dense_long_limit_32_competitive", gungraun_setup = setup_inherited_splitn_dense_long_limit_32_competitive)]
fn inherited_splitn_dense_long_limit_32_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .splitn(black_box(DENSE_LONG), black_box(32))
                .map(str::len)
                .sum::<usize>()
        })
        .sum()
}

fn setup_selected_splitn_dense_long_limit_32_competitive() -> &'static regex::Regex {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE
        .get_or_init(|| regex::Regex::new("(ab)").expect("competitive operation compiles"));
    assert_eq!(
        selected_splitn_dense_long_limit_32_competitive(reference),
        selected_splitn_dense_long_limit_32(),
        "selected_splitn_dense_long_limit_32_competitive differs from Regexity"
    );
    reference
}

#[metabench::benchmark(SELECTED_SPLITN_DENSE_LONG_LIMIT_32_COMPETITIVE, "operation_attribution", "selected_splitn_dense_long_limit_32_competitive", gungraun_setup = setup_selected_splitn_dense_long_limit_32_competitive)]
fn selected_splitn_dense_long_limit_32_competitive(reference: &'static regex::Regex) -> usize {
    (0..OUTPUT_ITERATIONS)
        .map(|_| {
            reference
                .splitn(black_box(DENSE_LONG), black_box(32))
                .map(str::len)
                .sum::<usize>()
        })
        .sum()
}

macro_rules! operation_benchmarks {
    ($($identity:ident => $function:ident $(($setup:path))?),+ $(,)?) => {
        fn criterion_benchmarks(criterion: &mut Criterion) {
            let mut group = criterion.benchmark_group("operation_attribution");
            group.sample_size(20);
            group.warm_up_time(Duration::from_millis(500));
            group.measurement_time(Duration::from_secs(2));
            $({ $(let input = $setup();)?
                group.bench_function($identity.benchmark_name(), |bencher| {
                    bencher.iter(|| $function($({ let _ = stringify!($setup); input })?));
                });
            })+
            group.finish();
        }

        metabench::main!(
            criterion = criterion_benchmarks,
            gungraun = { config = instruction_config(); },
            groups = {
                OPERATIONS { benchmarks = [$($identity),+], },
            },
        );
    };
}

operation_benchmarks!(
    INHERITED_IS_MATCH => inherited_is_match,
    SELECTED_IS_MATCH => selected_is_match,
    HELDOUT_2_ONEPASS_IS_MATCH => heldout_2_onepass_is_match,
    HELDOUT_2_SELECTED_IS_MATCH => heldout_2_selected_is_match,
    HELDOUT_4_ONEPASS_IS_MATCH => heldout_4_onepass_is_match,
    HELDOUT_4_SELECTED_IS_MATCH => heldout_4_selected_is_match,
    DFA_2_IS_MATCH => dfa_2_is_match,
    DFA_4_IS_MATCH => dfa_4_is_match,
    DFA_8_IS_MATCH => dfa_8_is_match,
    DFA_1_IS_MATCH => dfa_1_is_match,
    ONEPASS_1_IS_MATCH => onepass_1_is_match,
    DFA_3_IS_MATCH => dfa_3_is_match,
    ONEPASS_3_IS_MATCH => onepass_3_is_match,
    DFA_5_IS_MATCH => dfa_5_is_match,
    ONEPASS_5_IS_MATCH => onepass_5_is_match,
    DFA_6_IS_MATCH => dfa_6_is_match,
    ONEPASS_6_IS_MATCH => onepass_6_is_match,
    DFA_7_IS_MATCH => dfa_7_is_match,
    ONEPASS_7_IS_MATCH => onepass_7_is_match,
    DFA_CLASS_1_IS_MATCH => dfa_class_1_is_match,
    ONEPASS_CLASS_1_IS_MATCH => onepass_class_1_is_match,
    DFA_CLASS_2_IS_MATCH => dfa_class_2_is_match,
    ONEPASS_CLASS_2_IS_MATCH => onepass_class_2_is_match,
    DFA_CLASS_3_IS_MATCH => dfa_class_3_is_match,
    ONEPASS_CLASS_3_IS_MATCH => onepass_class_3_is_match,
    DFA_CLASS_4_IS_MATCH => dfa_class_4_is_match,
    ONEPASS_CLASS_4_IS_MATCH => onepass_class_4_is_match,
    DFA_CLASS_5_IS_MATCH => dfa_class_5_is_match,
    ONEPASS_CLASS_5_IS_MATCH => onepass_class_5_is_match,
    DFA_CLASS_6_IS_MATCH => dfa_class_6_is_match,
    ONEPASS_CLASS_6_IS_MATCH => onepass_class_6_is_match,
    DFA_CLASS_7_IS_MATCH => dfa_class_7_is_match,
    ONEPASS_CLASS_7_IS_MATCH => onepass_class_7_is_match,
    DFA_CLASS_8_IS_MATCH => dfa_class_8_is_match,
    ONEPASS_CLASS_8_IS_MATCH => onepass_class_8_is_match,
    DFA_CLASS_9_IS_MATCH => dfa_class_9_is_match,
    ONEPASS_CLASS_9_IS_MATCH => onepass_class_9_is_match,
    INHERITED_FIND => inherited_find,
    SELECTED_FIND => selected_find,
    INHERITED_CAPTURES => inherited_captures,
    SELECTED_CAPTURES => selected_captures,
    SINGLE_ELIGIBLE_ANCHORED_IS_MATCH_AT => single_eligible_anchored_is_match_at,
    DELEGATED_PUSH_FIND => delegated_push_find,
    INHERITED_REPLACE_SPARSE_SHORT => inherited_replace_sparse_short,
    SELECTED_REPLACE_SPARSE_SHORT => selected_replace_sparse_short,
    INHERITED_REPLACE_DENSE_LONG => inherited_replace_dense_long,
    SELECTED_REPLACE_DENSE_LONG => selected_replace_dense_long,
    INHERITED_REPLACE_CAPTURES_SPARSE_LONG => inherited_replace_captures_sparse_long,
    SELECTED_REPLACE_CAPTURES_SPARSE_LONG => selected_replace_captures_sparse_long,
    INHERITED_REPLACE_CAPTURES_DENSE_SHORT => inherited_replace_captures_dense_short,
    SELECTED_REPLACE_CAPTURES_DENSE_SHORT => selected_replace_captures_dense_short,
    INHERITED_REPLACE_EMPTY => inherited_replace_empty,
    SELECTED_REPLACE_EMPTY => selected_replace_empty,
    INHERITED_SPLIT_SPARSE_LONG => inherited_split_sparse_long,
    SELECTED_SPLIT_SPARSE_LONG => selected_split_sparse_long,
    INHERITED_SPLIT_DENSE_SHORT => inherited_split_dense_short,
    SELECTED_SPLIT_DENSE_SHORT => selected_split_dense_short,
    INHERITED_SPLIT_EMPTY => inherited_split_empty,
    SELECTED_SPLIT_EMPTY => selected_split_empty,
    INHERITED_SPLITN_DENSE_LONG_LIMIT_2 => inherited_splitn_dense_long_limit_2,
    SELECTED_SPLITN_DENSE_LONG_LIMIT_2 => selected_splitn_dense_long_limit_2,
    INHERITED_SPLITN_DENSE_LONG_LIMIT_32 => inherited_splitn_dense_long_limit_32,
    SELECTED_SPLITN_DENSE_LONG_LIMIT_32 => selected_splitn_dense_long_limit_32,

    INHERITED_IS_MATCH_COMPETITIVE => inherited_is_match_competitive(setup_inherited_is_match_competitive),
    SELECTED_IS_MATCH_COMPETITIVE => selected_is_match_competitive(setup_selected_is_match_competitive),
    HELDOUT_2_ONEPASS_IS_MATCH_COMPETITIVE => heldout_2_onepass_is_match_competitive(setup_heldout_2_onepass_is_match_competitive),
    HELDOUT_2_SELECTED_IS_MATCH_COMPETITIVE => heldout_2_selected_is_match_competitive(setup_heldout_2_selected_is_match_competitive),
    HELDOUT_4_ONEPASS_IS_MATCH_COMPETITIVE => heldout_4_onepass_is_match_competitive(setup_heldout_4_onepass_is_match_competitive),
    HELDOUT_4_SELECTED_IS_MATCH_COMPETITIVE => heldout_4_selected_is_match_competitive(setup_heldout_4_selected_is_match_competitive),
    DFA_2_IS_MATCH_COMPETITIVE => dfa_2_is_match_competitive(setup_dfa_2_is_match_competitive),
    DFA_4_IS_MATCH_COMPETITIVE => dfa_4_is_match_competitive(setup_dfa_4_is_match_competitive),
    DFA_8_IS_MATCH_COMPETITIVE => dfa_8_is_match_competitive(setup_dfa_8_is_match_competitive),
    DFA_1_IS_MATCH_COMPETITIVE => dfa_1_is_match_competitive(setup_dfa_1_is_match_competitive),
    ONEPASS_1_IS_MATCH_COMPETITIVE => onepass_1_is_match_competitive(setup_onepass_1_is_match_competitive),
    DFA_3_IS_MATCH_COMPETITIVE => dfa_3_is_match_competitive(setup_dfa_3_is_match_competitive),
    ONEPASS_3_IS_MATCH_COMPETITIVE => onepass_3_is_match_competitive(setup_onepass_3_is_match_competitive),
    DFA_5_IS_MATCH_COMPETITIVE => dfa_5_is_match_competitive(setup_dfa_5_is_match_competitive),
    ONEPASS_5_IS_MATCH_COMPETITIVE => onepass_5_is_match_competitive(setup_onepass_5_is_match_competitive),
    DFA_6_IS_MATCH_COMPETITIVE => dfa_6_is_match_competitive(setup_dfa_6_is_match_competitive),
    ONEPASS_6_IS_MATCH_COMPETITIVE => onepass_6_is_match_competitive(setup_onepass_6_is_match_competitive),
    DFA_7_IS_MATCH_COMPETITIVE => dfa_7_is_match_competitive(setup_dfa_7_is_match_competitive),
    ONEPASS_7_IS_MATCH_COMPETITIVE => onepass_7_is_match_competitive(setup_onepass_7_is_match_competitive),
    DFA_CLASS_1_IS_MATCH_COMPETITIVE => dfa_class_1_is_match_competitive(setup_dfa_class_1_is_match_competitive),
    ONEPASS_CLASS_1_IS_MATCH_COMPETITIVE => onepass_class_1_is_match_competitive(setup_onepass_class_1_is_match_competitive),
    DFA_CLASS_2_IS_MATCH_COMPETITIVE => dfa_class_2_is_match_competitive(setup_dfa_class_2_is_match_competitive),
    ONEPASS_CLASS_2_IS_MATCH_COMPETITIVE => onepass_class_2_is_match_competitive(setup_onepass_class_2_is_match_competitive),
    DFA_CLASS_3_IS_MATCH_COMPETITIVE => dfa_class_3_is_match_competitive(setup_dfa_class_3_is_match_competitive),
    ONEPASS_CLASS_3_IS_MATCH_COMPETITIVE => onepass_class_3_is_match_competitive(setup_onepass_class_3_is_match_competitive),
    DFA_CLASS_4_IS_MATCH_COMPETITIVE => dfa_class_4_is_match_competitive(setup_dfa_class_4_is_match_competitive),
    ONEPASS_CLASS_4_IS_MATCH_COMPETITIVE => onepass_class_4_is_match_competitive(setup_onepass_class_4_is_match_competitive),
    DFA_CLASS_5_IS_MATCH_COMPETITIVE => dfa_class_5_is_match_competitive(setup_dfa_class_5_is_match_competitive),
    ONEPASS_CLASS_5_IS_MATCH_COMPETITIVE => onepass_class_5_is_match_competitive(setup_onepass_class_5_is_match_competitive),
    DFA_CLASS_6_IS_MATCH_COMPETITIVE => dfa_class_6_is_match_competitive(setup_dfa_class_6_is_match_competitive),
    ONEPASS_CLASS_6_IS_MATCH_COMPETITIVE => onepass_class_6_is_match_competitive(setup_onepass_class_6_is_match_competitive),
    DFA_CLASS_7_IS_MATCH_COMPETITIVE => dfa_class_7_is_match_competitive(setup_dfa_class_7_is_match_competitive),
    ONEPASS_CLASS_7_IS_MATCH_COMPETITIVE => onepass_class_7_is_match_competitive(setup_onepass_class_7_is_match_competitive),
    DFA_CLASS_8_IS_MATCH_COMPETITIVE => dfa_class_8_is_match_competitive(setup_dfa_class_8_is_match_competitive),
    ONEPASS_CLASS_8_IS_MATCH_COMPETITIVE => onepass_class_8_is_match_competitive(setup_onepass_class_8_is_match_competitive),
    DFA_CLASS_9_IS_MATCH_COMPETITIVE => dfa_class_9_is_match_competitive(setup_dfa_class_9_is_match_competitive),
    ONEPASS_CLASS_9_IS_MATCH_COMPETITIVE => onepass_class_9_is_match_competitive(setup_onepass_class_9_is_match_competitive),
    INHERITED_FIND_COMPETITIVE => inherited_find_competitive(setup_inherited_find_competitive),
    SELECTED_FIND_COMPETITIVE => selected_find_competitive(setup_selected_find_competitive),
    INHERITED_CAPTURES_COMPETITIVE => inherited_captures_competitive(setup_inherited_captures_competitive),
    SELECTED_CAPTURES_COMPETITIVE => selected_captures_competitive(setup_selected_captures_competitive),
    SINGLE_ELIGIBLE_ANCHORED_IS_MATCH_AT_COMPETITIVE => single_eligible_anchored_is_match_at_competitive(setup_single_eligible_anchored_is_match_at_competitive),
    DELEGATED_PUSH_FIND_COMPETITIVE => delegated_push_find_competitive(setup_delegated_push_find_competitive),
    INHERITED_REPLACE_SPARSE_SHORT_COMPETITIVE => inherited_replace_sparse_short_competitive(setup_inherited_replace_sparse_short_competitive),
    SELECTED_REPLACE_SPARSE_SHORT_COMPETITIVE => selected_replace_sparse_short_competitive(setup_selected_replace_sparse_short_competitive),
    INHERITED_REPLACE_DENSE_LONG_COMPETITIVE => inherited_replace_dense_long_competitive(setup_inherited_replace_dense_long_competitive),
    SELECTED_REPLACE_DENSE_LONG_COMPETITIVE => selected_replace_dense_long_competitive(setup_selected_replace_dense_long_competitive),
    INHERITED_REPLACE_CAPTURES_SPARSE_LONG_COMPETITIVE => inherited_replace_captures_sparse_long_competitive(setup_inherited_replace_captures_sparse_long_competitive),
    SELECTED_REPLACE_CAPTURES_SPARSE_LONG_COMPETITIVE => selected_replace_captures_sparse_long_competitive(setup_selected_replace_captures_sparse_long_competitive),
    INHERITED_REPLACE_CAPTURES_DENSE_SHORT_COMPETITIVE => inherited_replace_captures_dense_short_competitive(setup_inherited_replace_captures_dense_short_competitive),
    SELECTED_REPLACE_CAPTURES_DENSE_SHORT_COMPETITIVE => selected_replace_captures_dense_short_competitive(setup_selected_replace_captures_dense_short_competitive),
    INHERITED_REPLACE_EMPTY_COMPETITIVE => inherited_replace_empty_competitive(setup_inherited_replace_empty_competitive),
    SELECTED_REPLACE_EMPTY_COMPETITIVE => selected_replace_empty_competitive(setup_selected_replace_empty_competitive),
    INHERITED_SPLIT_SPARSE_LONG_COMPETITIVE => inherited_split_sparse_long_competitive(setup_inherited_split_sparse_long_competitive),
    SELECTED_SPLIT_SPARSE_LONG_COMPETITIVE => selected_split_sparse_long_competitive(setup_selected_split_sparse_long_competitive),
    INHERITED_SPLIT_DENSE_SHORT_COMPETITIVE => inherited_split_dense_short_competitive(setup_inherited_split_dense_short_competitive),
    SELECTED_SPLIT_DENSE_SHORT_COMPETITIVE => selected_split_dense_short_competitive(setup_selected_split_dense_short_competitive),
    INHERITED_SPLIT_EMPTY_COMPETITIVE => inherited_split_empty_competitive(setup_inherited_split_empty_competitive),
    SELECTED_SPLIT_EMPTY_COMPETITIVE => selected_split_empty_competitive(setup_selected_split_empty_competitive),
    INHERITED_SPLITN_DENSE_LONG_LIMIT_2_COMPETITIVE => inherited_splitn_dense_long_limit_2_competitive(setup_inherited_splitn_dense_long_limit_2_competitive),
    SELECTED_SPLITN_DENSE_LONG_LIMIT_2_COMPETITIVE => selected_splitn_dense_long_limit_2_competitive(setup_selected_splitn_dense_long_limit_2_competitive),
    INHERITED_SPLITN_DENSE_LONG_LIMIT_32_COMPETITIVE => inherited_splitn_dense_long_limit_32_competitive(setup_inherited_splitn_dense_long_limit_32_competitive),
    SELECTED_SPLITN_DENSE_LONG_LIMIT_32_COMPETITIVE => selected_splitn_dense_long_limit_32_competitive(setup_selected_splitn_dense_long_limit_32_competitive),
);
