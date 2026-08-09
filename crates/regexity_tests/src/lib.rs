//! Differential regex test suite.
//!
//! Every tested pattern is built through **both** front-ends — the
//! [`regexity::RegexBuilder`] (at build time, in `build.rs`) and the
//! `regexity::regex!` macro (expanded into the generated file) — and the two are
//! asserted to agree. Wherever the `regex` crate can build the same pattern and
//! options, both front-ends are additionally checked against it (the oracle for
//! the shared-feature subset). Features the `regex` crate lacks (back-references,
//! look-around, atomic/possessive, conditionals, octal, right-to-left, byte
//! classes, AT&T POSIX leftmost-longest) carry explicit expectations instead.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::missing_panics_doc,
    clippy::too_many_lines,
    missing_docs,
    missing_debug_implementations,
    reason = "test crate"
)]
// This crate now inherits the workspace lints, which are tuned for published
// library code. The categories below are noise in a differential test harness
// built largely from `include!`d case tables and build-script-generated
// drivers, so they are suppressed once here rather than at hundreds of sites.
#![allow(
    unreachable_pub,
    clippy::must_use_candidate,
    clippy::return_self_not_must_use,
    clippy::use_self,
    clippy::semicolon_outside_block,
    clippy::struct_excessive_bools,
    clippy::if_then_some_else_none,
    clippy::ref_option,
    clippy::single_match_else,
    clippy::unused_peekable,
    clippy::tuple_array_conversions,
    reason = "test harness and generated case tables, not published API"
)]

include!("../model.rs");
include!("../corpus.rs");
include!("../att_cases.rs");
include!("../specs.rs");
include!("../mutation_core.rs");

use regexity::Regex;

/// The replacement template every differential snapshot substitutes.
///
/// It deliberately exercises expansion rather than a literal: `${0}` is the whole
/// match and `${1}` the first group, which is empty or absent for most corpus
/// patterns — and *how* an engine renders an absent group is exactly the kind of
/// difference a hand-written test never thinks to check. The braced form is used
/// because bare `$0|` would parse the name differently between engines.
const REPL: &str = "<${0}|${1}>";

/// The observable behaviours of a matcher on one haystack.
///
/// This is the whole differential contract: every field here is compared between
/// the two `regexity` front-ends and, wherever one exists, against the `regex`
/// crate. Adding a field widens every harness that snapshots — parity, AT&T,
/// specs, and the mutation core — which is why the replace, split and
/// `captures_read` surfaces are covered here rather than by bolting a separate
/// oracle onto each.
#[derive(Debug, PartialEq, Eq)]
pub struct Snap {
    pub is_match: bool,
    pub is_match_at: Vec<bool>,
    pub find: Option<(usize, usize)>,
    pub find_at: Vec<Option<(usize, usize)>>,
    pub find_iter: Vec<(usize, usize)>,
    pub captures: Option<Vec<Option<(usize, usize)>>>,
    pub captures_at: Vec<Option<Vec<Option<(usize, usize)>>>>,
    pub captures_iter: Vec<Vec<Option<(usize, usize)>>>,
    /// `captures_read` into a reused `CaptureLocations`. Must agree with
    /// `captures` — it is a separate code path, not a wrapper around it.
    pub captures_read: Option<Vec<Option<(usize, usize)>>>,
    pub captures_read_at: Vec<Option<Vec<Option<(usize, usize)>>>>,
    pub count: usize,
    pub count_span_bytes: usize,
    pub replace: String,
    pub replace_all: String,
    /// `replacen` with a limit of 2: distinguishes "replaces one" from
    /// "replaces all" on haystacks with three or more matches.
    pub replacen2: String,
    pub split: Vec<String>,
    /// `splitn` with a limit of 3, so the final piece keeps its unsplit tail.
    pub splitn3: Vec<String>,
}

/// Capture the observations from any `regexity` matcher.
pub fn snap<R: Regex>(re: &R, s: &str) -> Snap {
    let starts = s
        .char_indices()
        .map(|(index, _)| index)
        .chain(core::iter::once(s.len()))
        .collect::<Vec<_>>();
    let mut locs = re.capture_locations();
    let captures_read = re
        .captures_read(&mut locs, s)
        .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect());

    Snap {
        is_match: re.is_match(s),
        is_match_at: starts.iter().map(|&at| re.is_match_at(s, at)).collect(),
        find: re.find(s).map(|m| (m.start(), m.end())),
        find_at: starts
            .iter()
            .map(|&at| re.find_at(s, at).map(|m| (m.start(), m.end())))
            .collect(),
        find_iter: re.find_iter(s).map(|m| (m.start(), m.end())).collect(),
        captures: re.captures(s).map(|caps| {
            (0..caps.len())
                .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                .collect()
        }),
        captures_at: starts
            .iter()
            .map(|&at| {
                re.captures_at(s, at).map(|caps| {
                    (0..caps.len())
                        .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                        .collect()
                })
            })
            .collect(),
        captures_iter: re
            .captures_iter(s)
            .map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect(),
        captures_read,
        captures_read_at: starts
            .iter()
            .map(|&at| {
                re.captures_read_at(&mut locs, s, at)
                    .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect())
            })
            .collect(),
        count: re.count(s),
        count_span_bytes: re.count_span_bytes(s),
        replace: re.replace(s, REPL).into_owned(),
        replace_all: re.replace_all(s, REPL).into_owned(),
        replacen2: re.replacen(s, 2, REPL).into_owned(),
        split: re.split(s).map(str::to_owned).collect(),
        splitn3: re.splitn(s, 3).map(str::to_owned).collect(),
    }
}

/// The evaluator pair generated by `build.rs` for one `(pattern, opts)`: the
/// `RegexBuilder` front-end and (when expressible) the `regex!` front-end.
pub struct Evals {
    pub builder: Option<fn(&str) -> Snap>,
    pub mac: Option<fn(&str) -> Snap>,
}

/// The byte-haystack observations, mirroring [`Snap`].
///
/// Kept as a separate type rather than made generic over the haystack: the two
/// traits have distinct methods with distinct return types, and a shared
/// abstraction would have to be written by the same reasoning the emitters use,
/// which is exactly the reasoning under test.
#[derive(Debug, PartialEq, Eq)]
pub struct BSnap {
    pub is_match: bool,
    pub find: Option<(usize, usize)>,
    pub find_iter: Vec<(usize, usize)>,
    pub captures: Option<Vec<Option<(usize, usize)>>>,
    pub captures_read: Option<Vec<Option<(usize, usize)>>>,
    pub replace: Vec<u8>,
    pub replace_all: Vec<u8>,
    pub replacen2: Vec<u8>,
    pub split: Vec<Vec<u8>>,
    pub splitn3: Vec<Vec<u8>>,
}

/// Capture the observations from any `regexity` byte matcher.
pub fn bsnap<R: Regex<[u8]>>(re: &R, s: &[u8]) -> BSnap {
    let mut locs = re.capture_locations();
    let captures_read = re
        .captures_read(&mut locs, s)
        .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect());

    BSnap {
        is_match: re.is_match(s),
        find: re.find(s).map(|m| (m.start(), m.end())),
        find_iter: re.find_iter(s).map(|m| (m.start(), m.end())).collect(),
        captures: re.captures(s).map(|caps| {
            (0..caps.len())
                .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                .collect()
        }),
        captures_read,
        replace: re.replace(s, REPL.as_bytes()).into_owned(),
        replace_all: re.replace_all(s, REPL.as_bytes()).into_owned(),
        replacen2: re.replacen(s, 2, REPL.as_bytes()).into_owned(),
        split: re.split(s).map(<[u8]>::to_vec).collect(),
        splitn3: re.splitn(s, 3).map(<[u8]>::to_vec).collect(),
    }
}

/// One pooled `RegexSet` and its two front-ends.
pub struct SetCase {
    pub patterns: &'static [&'static str],
    pub builder: fn(&str) -> (bool, Vec<usize>),
    pub mac: fn(&str) -> (bool, Vec<usize>),
}

/// The byte-mode counterpart of [`Evals`]. Either front-end may be `None`: byte
/// mode rejects `\p{...}` and non-ASCII class members, so a share of the parity
/// corpus simply is not byte-expressible.
pub struct BEvals {
    pub builder: Option<fn(&[u8]) -> BSnap>,
    pub mac: Option<fn(&[u8]) -> BSnap>,
}

/// Haystacks applied to *every* parity pattern in addition to its own, for
/// breadth. Free of trailing line terminators (those interact with the `$`/`\Z`
/// divergence, which is pinned in the explicit tests).
pub static POOL: &[&str] = &[
    "",
    "a",
    "ab",
    "abc",
    "abcabc",
    "aaa",
    "xabcx",
    "ABC",
    "a.c",
    "a b c",
    "  spaced  ",
    "123",
    "00",
    "3.14",
    "x0FxFF",
    "foo bar baz",
    "café",
    "naïve façade",
    "Ω≈ç√",
    "snake_case_99",
    "tab\tsep",
    "mid\nline",
];

include!(concat!(env!("OUT_DIR"), "/misc_generated.rs"));

#[cfg(all(test, not(mutation_core)))]
mod att;
#[cfg(all(test, not(mutation_core)))]
mod byte_parity;
#[cfg(test)]
mod harness;
#[cfg(test)]
mod mutation_core_tests;
#[cfg(all(test, not(mutation_core)))]
mod parity;
#[cfg(all(test, not(mutation_core)))]
mod set_parity;
#[cfg(all(test, not(mutation_core)))]
mod specs;
