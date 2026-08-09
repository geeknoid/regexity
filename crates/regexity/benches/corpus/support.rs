//! Shared execution models for the fixed corpus comparisons.

use std::str;

use bstr::ByteSlice as _;
use regexity::CaptureLocations;

#[cfg(have_re2)]
pub(crate) use super::super::benchmark_scenario::Re2;
pub(crate) use super::super::benchmark_scenario::{ComparisonScenario, EngineArm, RE2_UNAVAILABLE};

/// The five corpus workload models, executed identically for both engines.
#[derive(Clone, Copy)]
pub(crate) enum Model {
    /// Non-overlapping match count.
    Count,
    /// Sum of matched byte-span lengths.
    CountSpans,
    /// Sum of populated capture-group counts across all matches.
    CountCaptures,
    /// Count of lines that match at least once.
    Grep,
    /// Sum of populated capture-group counts across all matches, per line.
    GrepCaptures,
}

/// How a search may legally resume after a match, so an empty match doesn't
/// loop forever: skip one byte over `[u8]`, one character over `str`.
trait Progress {
    fn next_match_start(&self, at: usize, end: usize) -> Option<usize>;
}

impl Progress for str {
    fn next_match_start(&self, at: usize, end: usize) -> Option<usize> {
        if end > at {
            return Some(end);
        }
        self[at..]
            .chars()
            .next()
            .map(|character| at + character.len_utf8())
    }
}

impl Progress for [u8] {
    fn next_match_start(&self, at: usize, end: usize) -> Option<usize> {
        if end > at {
            Some(end)
        } else {
            (at < self.len()).then_some(at + 1)
        }
    }
}

fn count_captures_with_locations<R, T>(
    regex: &R,
    locations: &mut CaptureLocations,
    haystack: &T,
) -> usize
where
    R: regexity::Regex<T>,
    T: ?Sized + Progress + regexity::Haystack,
{
    let mut total = 0;
    let mut at = 0;
    while let Some(matched) = regex.captures_read_at(locations, haystack, at) {
        total += locations.participating_len();
        let Some(next) = haystack.next_match_start(at, matched.end()) else {
            break;
        };
        at = next;
    }
    total
}

fn count_captures<R, T>(regex: &R, haystack: &T) -> usize
where
    R: regexity::Regex<T>,
    T: ?Sized + Progress + regexity::Haystack,
{
    let mut locations = regex.capture_locations();
    count_captures_with_locations(regex, &mut locations, haystack)
}

/// Runs `model` against a `str`-mode Regexity matcher (`unicode = true` cases).
pub(crate) fn run_str<R: regexity::Regex<str>>(model: Model, regex: &R, haystack: &str) -> usize {
    match model {
        Model::Count => regex.count(haystack),
        Model::CountSpans => regex.count_span_bytes(haystack),
        Model::CountCaptures => count_captures(regex, haystack),
        Model::Grep => haystack
            .as_bytes()
            .lines()
            .filter(|line| regex.is_match(str::from_utf8(line).unwrap()))
            .count(),
        Model::GrepCaptures => {
            let mut locations = regex.capture_locations();
            haystack
                .as_bytes()
                .lines()
                .map(|line| {
                    count_captures_with_locations(
                        regex,
                        &mut locations,
                        str::from_utf8(line).unwrap(),
                    )
                })
                .sum()
        }
    }
}

/// Runs `model` against a `[u8]`-mode Regexity matcher (`unicode = false` cases).
pub(crate) fn run_bytes<R: regexity::Regex<[u8]>>(
    model: Model,
    regex: &R,
    haystack: &[u8],
) -> usize {
    match model {
        Model::Count => regex.count(haystack),
        Model::CountSpans => regex.count_span_bytes(haystack),
        Model::CountCaptures => count_captures(regex, haystack),
        Model::Grep => haystack
            .lines()
            .filter(|line| regex.is_match(*line))
            .count(),
        Model::GrepCaptures => {
            let mut locations = regex.capture_locations();
            haystack
                .lines()
                .map(|line| count_captures_with_locations(regex, &mut locations, line))
                .sum()
        }
    }
}

/// Runs `model` against the `regex`-crate reference matcher. Always
/// byte-oriented (`regex::bytes::Regex`); `unicode` controls Unicode-aware
/// character classes, not the haystack representation.
pub(crate) fn run_reference(model: Model, regex: &regex::bytes::Regex, haystack: &[u8]) -> usize {
    match model {
        Model::Count => regex.find_iter(haystack).count(),
        Model::CountSpans => regex.find_iter(haystack).map(|matched| matched.len()).sum(),
        Model::CountCaptures => count_reference_captures(regex, haystack),
        Model::Grep => haystack.lines().filter(|line| regex.is_match(line)).count(),
        Model::GrepCaptures => haystack
            .lines()
            .map(|line| count_reference_captures(regex, line))
            .sum(),
    }
}

/// Populated-capture-group count across all non-overlapping matches of `regex`
/// in `haystack`, mirroring [`count_captures_with_locations`] for the
/// `regex`-crate reference engine.
fn count_reference_captures(regex: &regex::bytes::Regex, haystack: &[u8]) -> usize {
    let mut locations = regex.capture_locations();
    let mut total = 0;
    let mut at = 0;
    while let Some(matched) = regex.captures_read_at(&mut locations, haystack, at) {
        total += (0..locations.len())
            .filter(|&group| locations.get(group).is_some())
            .count();
        let Some(next) = haystack.next_match_start(at, matched.end()) else {
            break;
        };
        at = next;
    }
    total
}

/// Runs `model` against the PCRE2 comparison arm (JIT-compiled). Mirrors
/// [`run_reference`] exactly; `pcre2::bytes::Regex` follows the same API as
/// `regex::bytes::Regex`, down to `CaptureLocations::get` returning `None`
/// for a non-participating group (not merely an empty one).
pub(crate) fn run_pcre2(model: Model, regex: &pcre2::bytes::Regex, haystack: &[u8]) -> usize {
    match model {
        Model::Count => {
            let mut count = 0;
            for matched in regex.find_iter(haystack) {
                matched.expect("PCRE2 find_iter match");
                count += 1;
            }
            count
        }
        // `pcre2::bytes::Regex::find_iter` yields `Result<Match, Error>` (unlike
        // `regex::bytes::Regex`'s infallible `Match`), so each item needs
        // unwrapping before its span can be measured.
        Model::CountSpans => regex
            .find_iter(haystack)
            .map(|matched| {
                let matched = matched.expect("PCRE2 find_iter match");
                matched.end() - matched.start()
            })
            .sum(),
        Model::CountCaptures => count_pcre2_captures(regex, haystack),
        Model::Grep => haystack
            .lines()
            .filter(|line| regex.is_match(line).unwrap_or(false))
            .count(),
        Model::GrepCaptures => haystack
            .lines()
            .map(|line| count_pcre2_captures(regex, line))
            .sum(),
    }
}

/// Populated-capture-group count across all non-overlapping matches, for the
/// PCRE2 comparison engine; mirrors [`count_reference_captures`].
fn count_pcre2_captures(regex: &pcre2::bytes::Regex, haystack: &[u8]) -> usize {
    let mut locations = regex.capture_locations();
    let mut total = 0;
    let mut at = 0;
    while let Ok(Some(matched)) = regex.captures_read_at(&mut locations, haystack, at) {
        total += (0..locations.len())
            .filter(|&group| locations.get(group).is_some())
            .count();
        let Some(next) = haystack.next_match_start(at, matched.end()) else {
            break;
        };
        at = next;
    }
    total
}

/// Runs `model` against the RE2 comparison arm. Mirrors [`run_reference`]'s
/// non-overlapping-match iteration, but built directly on [`Re2::match_at`]
/// since RE2 has no `find_iter`/`captures_read_at`-shaped API of its own.
#[cfg(have_re2)]
pub(crate) fn run_re2(model: Model, regex: &Re2, haystack: &str) -> usize {
    let bytes = haystack.as_bytes();
    match model {
        Model::Count => {
            let mut total = 0;
            let mut at = 0;
            while let Some((start, end, _)) = regex.match_at(bytes, at) {
                total += 1;
                let Some(next) = bytes.next_match_start(at.max(start), end) else {
                    break;
                };
                at = next;
            }
            total
        }
        Model::CountSpans => {
            let mut total = 0;
            let mut at = 0;
            while let Some((start, end, _)) = regex.match_at(bytes, at) {
                total += end - start;
                let Some(next) = bytes.next_match_start(at.max(start), end) else {
                    break;
                };
                at = next;
            }
            total
        }
        Model::CountCaptures => count_re2_captures(regex, bytes),
        Model::Grep => bytes.lines().filter(|line| regex.is_match(line)).count(),
        Model::GrepCaptures => bytes
            .lines()
            .map(|line| count_re2_captures(regex, line))
            .sum(),
    }
}

/// Populated-capture-group count across all non-overlapping matches, for the
/// RE2 comparison engine; mirrors [`count_reference_captures`]. Group 0 (the
/// whole match) always participates and is counted alongside the explicit
/// capture groups [`Re2::match_at`] reports.
#[cfg(have_re2)]
fn count_re2_captures(regex: &Re2, haystack: &[u8]) -> usize {
    let mut total = 0;
    let mut at = 0;
    while let Some((start, end, groups)) = regex.match_at(haystack, at) {
        total += 1 + groups.iter().filter(|group| group.is_some()).count();
        let Some(next) = haystack.next_match_start(at.max(start), end) else {
            break;
        };
        at = next;
    }
    total
}
