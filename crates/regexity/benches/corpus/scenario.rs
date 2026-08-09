#![expect(
    clippy::allow_attributes,
    reason = "benchmark and test consumers read different metadata fields"
)]

/// One workload in the unified performance benchmark.
#[cfg_attr(
    test,
    allow(dead_code, reason = "parity tests do not read report metadata")
)]
pub(crate) struct Scenario {
    /// Criterion benchmark id / report row name.
    pub(crate) name: &'static str,
    /// The report section this belongs to.
    pub(crate) group: &'static str,
    /// One line on what this case exercises, for the report.
    pub(crate) about: &'static str,
    /// A human-readable size of the effective haystack, e.g. `"878.0 KB"`.
    pub(crate) size: &'static str,
    /// The input, shared for the process.
    pub(crate) input: fn() -> &'static str,
    /// This crate's arm.
    pub(crate) ours: fn(&str) -> usize,
    /// The `regex` crate doing the identical job.
    pub(crate) theirs: fn(&str) -> usize,
}

/// A comparison-engine arm for one [`Scenario`]: either it reproduces the
/// scenario's answer, or it doesn't run this case at all, with the exact
/// reason recorded rather than silently omitted.
#[derive(Clone, Copy)]
pub(crate) enum EngineArm {
    /// Runs the identical case; expected to reproduce the answer exactly.
    Supported(fn(&str) -> usize),
    /// This engine cannot correctly execute this case: a missing API, a
    /// compile-time rejection, or a genuine semantic gap versus the expected
    /// answer. The pattern, flags, haystack, and expected answer are never
    /// altered to route around this.
    Unsupported(&'static str),
}

/// The PCRE2 and RE2 comparison arms for one [`Scenario`] (matched by `name`).
pub(crate) struct ComparisonScenario {
    /// Matches the [`Scenario::name`] this comparison belongs to.
    pub(crate) name: &'static str,
    /// PCRE2 (with JIT), or the reason it does not run this case.
    pub(crate) pcre2: EngineArm,
    /// Google RE2, or the reason it does not run this case.
    pub(crate) re2: EngineArm,
}

#[allow(
    dead_code,
    reason = "only builds without RE2 and the benchmark contract tests use this marker"
)]
pub(crate) const RE2_UNAVAILABLE: &str = "RE2 comparison engine not available in this build: enable the bench-re2 feature and provide the system RE2/Abseil libraries.";

// The optional native shim supplies the RE2 comparison engine.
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
pub(crate) struct Re2 {
    handle: *mut std::os::raw::c_void,
    num_groups: usize,
}

// RE2 documents `RE2::Match` as safe to call concurrently on the same
// compiled object from multiple threads once construction has completed.
#[cfg(have_re2)]
// SAFETY: RE2 synchronizes its internal caches; the handle is immutable after compilation.
unsafe impl Send for Re2 {}
#[cfg(have_re2)]
// SAFETY: shared access calls RE2's thread-safe Match operation on an immutable handle.
unsafe impl Sync for Re2 {}

#[cfg(have_re2)]
impl Re2 {
    /// Compiles `pattern`. `latin1` mirrors the corpus's `unicode` flag,
    /// inverted: RE2 encodes as UTF-8 or Latin-1, never both.
    pub(crate) fn compile(
        pattern: &str,
        case_insensitive: bool,
        unicode: bool,
    ) -> Result<Self, String> {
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
        if handle.is_null() {
            return Err("re2_compile failed (null handle)".to_owned());
        }
        // SAFETY: `handle` is non-null and was just returned by `re2_compile` above.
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
        let num_groups = usize::try_from(unsafe { re2_ffi::re2_num_groups(handle) })
            .expect("RE2 reports a nonnegative capture count");
        Ok(Self { handle, num_groups })
    }

    /// The leftmost match at or after byte offset `at` in `haystack`, if
    /// any: `(start, end, groups)`, where `groups[i]` is `Some((start, end))`
    /// for a participating capture group `i + 1`, `None` for one that did
    /// not participate (distinct from one that matched an empty span).
    #[expect(
        clippy::type_complexity,
        reason = "the result contains the overall span and each optional capture span"
    )]
    pub(crate) fn match_at(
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
            .map(|i| {
                (starts[i] >= 0).then(|| {
                    (
                        usize::try_from(starts[i]).expect("RE2 capture start fits the haystack"),
                        usize::try_from(ends[i]).expect("RE2 capture end fits the haystack"),
                    )
                })
            })
            .collect();
        Some((
            usize::try_from(starts[0]).expect("RE2 match start fits the haystack"),
            usize::try_from(ends[0]).expect("RE2 match end fits the haystack"),
            groups,
        ))
    }

    pub(crate) fn is_match(&self, haystack: &[u8]) -> bool {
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
