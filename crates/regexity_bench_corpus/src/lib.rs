//! Checked-in corpus workloads for Regexity's performance benchmark.
//!
//! `build.rs` reads the checked-in fixtures under `fixtures/` (see
//! `PROVENANCE.md` for their origin and licensing) and the case table in
//! `fixtures/manifest.rs`, and emits one Regexity matcher, one `regex`-crate
//! reference matcher, and one [`Scenario`] per case into `$OUT_DIR/generated.rs`,
//! `include!`d below. This module supplies the shared harness those generated
//! cases call into: the five workload models (`count`, `count-spans`,
//! `count-captures`, `grep`, `grep-captures`), executed identically for both
//! engines.
//!
//! This crate is `publish = false` and a `[dev-dependencies]`-only path
//! dependency of `regexity`: it supplies [`SCENARIOS`] to the one Criterion
//! suite and registry `docs/PERF.md` reports on. Nothing here ships in the
//! published crate or runs for a normal `cargo build`.
#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    reason = "internal benchmark support crate, not published"
)]

use bstr::ByteSlice as _;
use regexity::CaptureLocations;

/// One workload in the unified performance benchmark.
pub struct Scenario {
    /// Criterion benchmark id / report row name.
    pub name: &'static str,
    /// The report section this belongs to.
    pub group: &'static str,
    /// One line on what this case exercises, for the report.
    pub about: &'static str,
    /// A human-readable size of the effective haystack, e.g. `"878.0 KB"`.
    pub size: &'static str,
    /// The input, generated once per process.
    pub input: fn() -> &'static str,
    /// This crate's arm.
    pub ours: fn(&str) -> usize,
    /// The `regex` crate doing the identical job.
    pub theirs: fn(&str) -> usize,
}

/// A comparison-engine arm for one [`Scenario`]: either it reproduces the
/// scenario's recorded answer, or it doesn't run this case at all, with the
/// exact reason recorded rather than silently omitted.
#[derive(Clone, Copy)]
pub enum EngineArm {
    /// Runs the identical case; expected to reproduce the recorded answer
    /// exactly.
    Supported(fn(&str) -> usize),
    /// This engine cannot correctly execute this case: a compile-time
    /// rejection (e.g. a pattern too large, or a repetition bound the engine
    /// refuses) or a genuine semantic gap versus the recorded answer (e.g.
    /// an ASCII-only character class where Unicode-aware matching is
    /// required). The pattern, flags, haystack, and expected answer are never
    /// altered to route around this; see `fixtures/manifest.rs`.
    Unsupported(&'static str),
}

/// The PCRE2 and RE2 comparison arms for one corpus [`Scenario`] (matched by
/// `name`). Only `regexity_bench_corpus`'s own cases have an entry; the
/// hand-written `customer_suite.rs` scenarios in `crates/regexity/benches`
/// are out of this benchmark's scope and have none.
pub struct ComparisonScenario {
    /// Matches the [`Scenario::name`] this comparison belongs to.
    pub name: &'static str,
    /// PCRE2 (with JIT), or the reason it does not run this case.
    pub pcre2: EngineArm,
    /// Google RE2, or the reason it does not run this case.
    pub re2: EngineArm,
}

/// The five corpus workload models, executed identically for both engines.
#[derive(Clone, Copy)]
pub enum Model {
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
    let groups = regex.captures_len();
    let mut total = 0;
    let mut at = 0;
    while let Some(matched) = regex.captures_read_at(locations, haystack, at) {
        total += (0..groups)
            .filter(|&group| locations.get(group).is_some())
            .count();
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
pub fn run_str<R: regexity::Regex<str>>(model: Model, regex: &R, haystack: &str) -> usize {
    match model {
        Model::Count => regex.count(haystack),
        Model::CountSpans => regex.count_span_bytes(haystack),
        Model::CountCaptures => count_captures(regex, haystack),
        Model::Grep => haystack
            .as_bytes()
            .lines()
            .filter(|line| regex.is_match(std::str::from_utf8(line).unwrap()))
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
                        std::str::from_utf8(line).unwrap(),
                    )
                })
                .sum()
        }
    }
}

/// Runs `model` against a `[u8]`-mode Regexity matcher (`unicode = false` cases).
pub fn run_bytes<R: regexity::Regex<[u8]>>(model: Model, regex: &R, haystack: &[u8]) -> usize {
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
pub fn run_reference(model: Model, regex: &regex::bytes::Regex, haystack: &[u8]) -> usize {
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
pub fn run_pcre2(model: Model, regex: &pcre2::bytes::Regex, haystack: &[u8]) -> usize {
    match model {
        Model::Count => regex.find_iter(haystack).count(),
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

// RE2 has no maintained lightweight Rust binding on crates.io (see
// `PROVENANCE.md`), so this crate's `build.rs` compiles a small hand-rolled
// C++ FFI shim (`re2_shim/`) against the system RE2 + Abseil C++ libraries
// and, on success, sets the `have_re2` cfg. That compilation is allowed to
// fail (e.g. `libre2-dev`/`libabsl-dev` not installed) without breaking the
// rest of this crate: every RE2 arm just reports `Unsupported` with the
// missing-library reason instead. Everything below only exists in a build
// where `build.rs` confirmed the shim actually compiled and linked.
#[cfg(have_re2)]
mod re2_ffi {
    use std::os::raw::{c_char, c_int, c_void};

    unsafe extern "C" {
        pub(crate) fn re2_compile(
            pattern: *const c_char,
            pattern_len: usize,
            case_insensitive: c_int,
            latin1: c_int,
        ) -> *mut c_void;
        pub(crate) fn re2_ok(handle: *mut c_void) -> c_int;
        pub(crate) fn re2_error(handle: *mut c_void, buf: *mut c_char, buf_len: usize) -> usize;
        pub(crate) fn re2_num_groups(handle: *mut c_void) -> c_int;
        pub(crate) fn re2_free(handle: *mut c_void);
        pub(crate) fn re2_match_at(
            handle: *mut c_void,
            text: *const c_char,
            text_len: usize,
            start_pos: usize,
            out_starts: *mut i64,
            out_ends: *mut i64,
            n: usize,
        ) -> c_int;
    }
}

/// A compiled RE2 pattern, reached through `re2_shim/`. See that module's
/// header for the exact C ABI and the participation-tracking rationale.
#[cfg(have_re2)]
pub struct Re2 {
    handle: *mut std::os::raw::c_void,
    num_groups: usize,
}

// RE2 documents `RE2::Match` as safe to call concurrently on the same
// compiled object from multiple threads once construction has completed
// (the only mutation `Match` performs -- lazy DFA/JIT state caching -- is
// internally synchronised by RE2 itself). `Re2` never mutates its `handle`
// after `compile` returns, so both moving it across threads and sharing it
// behind a shared reference (as `OnceLock<Re2>` in generated code does) are
// sound.
#[cfg(have_re2)]
unsafe impl Send for Re2 {}
#[cfg(have_re2)]
unsafe impl Sync for Re2 {}

#[cfg(have_re2)]
impl Re2 {
    /// Compiles `pattern`. `latin1` mirrors the corpus's `unicode` flag,
    /// inverted: RE2 encodes as UTF-8 or Latin-1, never both, so
    /// `unicode == false` selects Latin-1 (matching the `regex`
    /// crate/Regexity's own ASCII-oriented byte mode for those cases).
    pub fn compile(pattern: &str, case_insensitive: bool, unicode: bool) -> Result<Self, String> {
        // SAFETY: `pattern.as_ptr()`/`len()` describe a valid, live UTF-8
        // byte range for the duration of this call; `re2_compile` copies
        // whatever bytes it needs before returning.
        let handle = unsafe {
            re2_ffi::re2_compile(
                pattern.as_ptr().cast(),
                pattern.len(),
                i32::from(case_insensitive),
                i32::from(!unicode),
            )
        };
        // SAFETY: `handle` was just returned by `re2_compile` above.
        if unsafe { re2_ffi::re2_ok(handle) } == 0 {
            let mut buf = vec![0_u8; 4096];
            // SAFETY: `buf` is a valid, appropriately sized writable buffer;
            // `handle` is the live handle being queried for its own error.
            let written = unsafe { re2_ffi::re2_error(handle, buf.as_mut_ptr().cast(), buf.len()) };
            buf.truncate(written.min(buf.len()));
            let message = String::from_utf8_lossy(&buf).into_owned();
            // SAFETY: `handle` is not used again after this.
            unsafe { re2_ffi::re2_free(handle) };
            return Err(message);
        }
        // SAFETY: `handle` is the live, `ok()` handle just checked above.
        let num_groups = unsafe { re2_ffi::re2_num_groups(handle) } as usize;
        Ok(Self { handle, num_groups })
    }

    /// The leftmost match at or after byte offset `at` in `haystack`, if
    /// any: `(start, end, groups)`, where `groups[i]` is `Some((start, end))`
    /// for a participating capture group `i + 1`, `None` for one that did
    /// not participate (distinct from one that matched an empty span).
    fn match_at(
        &self,
        haystack: &[u8],
        at: usize,
    ) -> Option<(usize, usize, Vec<Option<(usize, usize)>>)> {
        let n = self.num_groups + 1;
        let mut starts = vec![0_i64; n];
        let mut ends = vec![0_i64; n];
        // SAFETY: `self.handle` is a live handle for this object's lifetime;
        // `haystack` outlives this call; `starts`/`ends` are valid, `n`-long
        // writable buffers matching the `n` passed.
        let found = unsafe {
            re2_ffi::re2_match_at(
                self.handle,
                haystack.as_ptr().cast(),
                haystack.len(),
                at,
                starts.as_mut_ptr(),
                ends.as_mut_ptr(),
                n,
            )
        };
        if found == 0 {
            return None;
        }
        let groups = (1..n)
            .map(|i| (starts[i] >= 0).then(|| (starts[i] as usize, ends[i] as usize)))
            .collect();
        Some((starts[0] as usize, ends[0] as usize, groups))
    }

    fn is_match(&self, haystack: &[u8]) -> bool {
        self.match_at(haystack, 0).is_some()
    }
}

#[cfg(have_re2)]
impl Drop for Re2 {
    fn drop(&mut self) {
        // SAFETY: `self.handle` was allocated by `re2_compile` in `compile`
        // and is not accessed again after this.
        unsafe { re2_ffi::re2_free(self.handle) };
    }
}

/// Runs `model` against the RE2 comparison arm. Mirrors [`run_reference`]'s
/// non-overlapping-match iteration, but built directly on [`Re2::match_at`]
/// since RE2 has no `find_iter`/`captures_read_at`-shaped API of its own.
#[cfg(have_re2)]
pub fn run_re2(model: Model, regex: &Re2, haystack: &str) -> usize {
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

include!(concat!(env!("OUT_DIR"), "/generated.rs"));
