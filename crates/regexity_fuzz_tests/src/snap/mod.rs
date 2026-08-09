pub(crate) mod bytes;
pub(crate) mod push;

use crate::REGEX_CASES;
use crate::input::clamp;
use core::iter;

/// The observable behaviour of a matcher on one haystack.
///
/// Captured as plain data so the two engines can be compared field by field and
/// any difference printed verbatim.
#[derive(Debug, PartialEq, Eq)]
pub struct Snap {
    pub is_match: bool,
    pub is_match_at: Vec<bool>,
    pub find: Option<(usize, usize)>,
    pub find_at: Vec<Option<(usize, usize)>>,
    pub find_iter: Vec<(usize, usize)>,
    pub captures: Option<Vec<Option<(usize, usize)>>>,
    #[expect(
        clippy::type_complexity,
        reason = "outer optional matches contain independently optional capture-group spans"
    )]
    pub captures_at: Vec<Option<Vec<Option<(usize, usize)>>>>,
    pub captures_iter: Vec<Vec<Option<(usize, usize)>>>,
    /// `captures_read` into a reused `CaptureLocations`. A separate code path
    /// from `captures` rather than a wrapper around it, so it must be observed
    /// separately.
    pub captures_read: Option<Vec<Option<(usize, usize)>>>,
    #[expect(
        clippy::type_complexity,
        reason = "outer optional matches contain independently optional capture-group spans"
    )]
    pub captures_read_at: Vec<Option<Vec<Option<(usize, usize)>>>>,
    pub count: usize,
    pub count_span_bytes: usize,
    pub replace: String,
    pub replace_all: String,
    /// `replacen` with a limit of 2, which distinguishes "replaces one" from
    /// "replaces all" on a haystack with three or more matches.
    pub replacen2: String,
    pub split: Vec<String>,
    /// `splitn` with a limit of 3, so the final piece keeps its unsplit tail.
    pub splitn3: Vec<String>,
}

/// The subset of [`crate::Snap`] that every oracle can express.
///
/// `fancy-regex` has no `replacen`/`splitn`, and the Node and Python bridges
/// would have to reimplement regexity's replacement-template syntax to report
/// the wider fields at all -- which would make the harness compare this crate
/// against a reimplementation of itself. Those three oracles compare cores; the
/// `regex` crate, whose API and `${n}` template syntax regexity's are modelled
/// on, compares whole [`crate::Snap`]s.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Core {
    pub is_match: bool,
    pub find: Option<(usize, usize)>,
    pub find_iter: Vec<(usize, usize)>,
    pub captures: Option<Vec<Option<(usize, usize)>>>,
}

impl Snap {
    /// Drop the fields an oracle without a replace/split API cannot supply.
    #[must_use]
    pub fn core(self) -> Core {
        Core {
            is_match: self.is_match,
            find: self.find,
            find_iter: self.find_iter,
            captures: self.captures,
        }
    }
}

/// The replacement template every snapshot substitutes.
///
/// Deliberately an expansion rather than a literal: `${0}` is the whole match
/// and `${1}` the first group, which is absent for most generated patterns --
/// and *how* an engine renders an absent group is exactly the kind of difference
/// no hand-written test thinks to check. The braced form avoids the two engines
/// parsing the name differently. Same template as the parity corpus in
/// `regexity_differential_tests`, so a disagreement means the same thing in both harnesses.
pub(super) const REPL: &str = "<${0}|${1}>";

/// Snapshot one `REGEX_CASES` entry, for tests that inspect the snapshot itself
/// rather than compare it against an oracle.
#[must_use]
pub fn snap_of_regex_case(idx: usize, haystack: &str) -> Snap {
    (REGEX_CASES[idx].eval)(clamp(haystack))
}

/// Snapshot a compiled `regexity` matcher.
pub fn snap<R>(re: &R, s: &str) -> Snap
where
    R: regexity::Regex,
{
    let checkpoint = || {
        if s.len() > crate::MAX_HAYSTACK_LONG {
            crate::watchdog::checkpoint();
        }
    };
    let starts = s
        .char_indices()
        .map(|(index, _)| index)
        .chain(iter::once(s.len()))
        .collect::<Vec<_>>();
    let mut locs = re.capture_locations();
    let captures_read = re
        .captures_read(&mut locs, s)
        .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect());
    checkpoint();
    let find_at = starts
        .iter()
        .map(|&start| re.find_at(s, start).map(|m| (m.start(), m.end())))
        .collect();
    checkpoint();
    let captures_at = starts
        .iter()
        .map(|&start| {
            re.captures_at(s, start).map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
        })
        .collect();
    checkpoint();
    let captures_read_at = starts
        .iter()
        .map(|&start| {
            re.captures_read_at(&mut locs, s, start)
                .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect())
        })
        .collect();
    checkpoint();
    let is_match_at = starts
        .iter()
        .map(|&start| re.is_match_at(s, start))
        .collect();
    checkpoint();

    Snap {
        is_match: re.is_match(s),
        is_match_at,
        find: re.find(s).map(|m| (m.start(), m.end())),
        find_at,
        find_iter: re.find_iter(s).map(|m| (m.start(), m.end())).collect(),
        captures: re.captures(s).map(|c| {
            (0..c.len())
                .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                .collect()
        }),
        captures_at,
        captures_iter: re
            .captures_iter(s)
            .map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect(),
        captures_read,
        captures_read_at,
        count: re.count(s),
        count_span_bytes: re.count_span_bytes(s),
        replace: re.replace(s, REPL).into_owned(),
        replace_all: re.replace_all(s, REPL).into_owned(),
        replacen2: re.replacen(s, 2, REPL).into_owned(),
        split: re.split(s).map(str::to_owned).collect(),
        splitn3: re.splitn(s, 3).map(str::to_owned).collect(),
    }
}

/// Snapshot the `regex` oracle for a default Rust-dialect pattern.
///
/// # Panics
///
/// Panics if `pattern` is not accepted by `regex`.
pub fn regex_snap(pattern: &str, s: &str) -> Snap {
    let oracle = regex::Regex::new(pattern).expect("matrix patterns are regex-compatible");
    snap_of_regex_oracle(&oracle, s)
}

/// Snapshot a `regex`-crate oracle the same way [`snap`] snapshots regexity,
/// so the two [`crate::Snap`]s can be compared field by field.
pub(super) fn snap_of_regex_oracle(oracle: &regex::Regex, haystack: &str) -> Snap {
    let starts = haystack
        .char_indices()
        .map(|(index, _)| index)
        .chain(iter::once(haystack.len()))
        .collect::<Vec<_>>();
    let mut locs = oracle.capture_locations();
    let captures_read = oracle
        .captures_read(&mut locs, haystack)
        .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect());
    let find_at = starts
        .iter()
        .map(|&start| {
            oracle
                .find_at(haystack, start)
                .map(|m| (m.start(), m.end()))
        })
        .collect();
    let captures_at = starts
        .iter()
        .map(|&start| {
            oracle.captures_at(haystack, start).map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
        })
        .collect();
    let captures_read_at = starts
        .iter()
        .map(|&start| {
            oracle
                .captures_read_at(&mut locs, haystack, start)
                .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect())
        })
        .collect();
    Snap {
        is_match: oracle.is_match(haystack),
        is_match_at: starts
            .iter()
            .map(|&start| oracle.is_match_at(haystack, start))
            .collect(),
        find: oracle.find(haystack).map(|m| (m.start(), m.end())),
        find_at,
        find_iter: oracle
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect(),
        captures: oracle.captures(haystack).map(|c| {
            (0..c.len())
                .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                .collect()
        }),
        captures_at,
        captures_iter: oracle
            .captures_iter(haystack)
            .map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect(),
        captures_read,
        captures_read_at,
        count: oracle.find_iter(haystack).count(),
        count_span_bytes: oracle.find_iter(haystack).map(|m| m.len()).sum(),
        replace: oracle.replace(haystack, REPL).into_owned(),
        replace_all: oracle.replace_all(haystack, REPL).into_owned(),
        replacen2: oracle.replacen(haystack, 2, REPL).into_owned(),
        split: oracle.split(haystack).map(str::to_owned).collect(),
        splitn3: oracle.splitn(haystack, 3).map(str::to_owned).collect(),
    }
}
